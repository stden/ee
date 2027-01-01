import EestiSpec.Core
import EestiSpec.Dictionary

/-!
# HTTP API, защита `POST /progress`, кэш PDF-словаря, MCP-инструменты и OAuth 2.1

Соответствует `backend/eesti-trainer-backend/src/main.rs`, `dictionary_pdf.rs`,
`backend/eesti-trainer-mcp/src/main.rs` и `http.rs`.
-/

namespace EestiSpec

/-- Константы защиты API и генерации PDF-словаря. -/
def ALLOWED_ORIGIN           : String := "https://ee.hara.center"
def PROGRESS_RATE_WINDOW_SEC : Nat := 60
def PROGRESS_RATE_MAX_REQ    : Nat := 120
def PROGRESS_RATE_MAX_KEYS   : Nat := 4096

def PDF_DB_TIMEOUT_SEC       : Nat := 5
def PDF_RENDER_TIMEOUT_SEC   : Nat := 20
def PDF_MAX_CONCURRENT_JOBS  : Nat := 2

/-- Все маршруты REST API бэкенда. -/
inductive ApiRoute where
  | getHealth
  | getExercises
  | getColors
  | getVerbs
  | getGradation
  | getVocabulary
  | getDictionaryPdf (download : Bool)
  | getProgress
  | postProgress
  | getAnswers (word : Option String) (limit : Option Nat)
  deriving Repr, DecidableEq

/-- Чистая модель проверки `Origin` и rate limit в `POST /progress`.
    Возвращает HTTP-код отказа (`403` / `429`) или `200` при допуске к записи. -/
def evaluateProgressGuard (inProduction : Bool) (originHeader : Option String)
    (rateAllowed : Bool) : Nat :=
  match originHeader with
  | some orig =>
      if orig != ALLOWED_ORIGIN then 403
      else if !rateAllowed then 429
      else 200
  | none =>
      if inProduction then 403
      else if !rateAllowed then 429
      else 200

/-- Контракт безопасности и кэширования `GET /dictionary.pdf`. -/
structure DictionaryPdfSpec where
  snapshotBytes     : String
  cachedSnapshot    : Option String
  typstInvoked      : Bool
  hasDbUrlInEnv     : Bool
  outputStartsPdf   : Bool
  cacheControl      : String
  download          : Bool
  disposition       : String
  cache_hit_no_exec : cachedSnapshot = some snapshotBytes → typstInvoked = false
  no_secret_leak    : typstInvoked = true → hasDbUrlInEnv = false
  valid_pdf_magic   : typstInvoked = true → outputStartsPdf = true
  no_store_header   : cacheControl = "no-store"
  disposition_match :
    (download = true → disposition = "attachment; filename=\"eesti-sonastik.pdf\"") ∧
    (download = false → disposition = "inline; filename=\"eesti-sonastik.pdf\"")

/-- Все 13 инструментов MCP-сервера. -/
inductive McpTool where
  | list_exercises | get_exercise | list_colors | list_verbs
  | list_gradation | list_vocabulary | list_progress | list_answers
  | vocabulary_next | vocabulary_check
  | dictionary_check | dictionary_update | dictionary_add
  deriving Repr, DecidableEq, BEq

def McpTool.all : List McpTool :=
  [ .list_exercises, .get_exercise, .list_colors, .list_verbs
  , .list_gradation, .list_vocabulary, .list_progress, .list_answers
  , .vocabulary_next, .vocabulary_check
  , .dictionary_check, .dictionary_update, .dictionary_add ]

/-- Ответ `vocabulary_next`: передаёт подсказки EN/RU/TR и номер слова,
    но никогда не раскрывает само эстонское слово (`hasWordField = false`). -/
structure VocabNextPayload where
  id           : Nat
  theme        : String
  trns         : Translations
  hasWordField : Bool
  hides_answer : hasWordField = false

/-- Параметры безопасности OAuth 2.1 (Streamable HTTP транспорт `/mcp`). -/
def CODE_TTL_SECS         : Nat := 300
def ACCESS_TTL_SECS       : Nat := 3600
def REFRESH_TTL_SECS      : Nat := 30 * 86400
def MAX_REDIRECT_URIS     : Nat := 10
def MAX_CLIENT_NAME_CHARS : Nat := 100
def MAX_DCR_CLIENTS       : Nat := 200
def MIN_TOKEN_BYTES       : Nat := 32

inductive PkceMethod where
  | S256
  deriving Repr, DecidableEq, BEq

/-- Состояние authorization code в таблице `mcp_oauth_codes`. -/
structure AuthCodeState where
  code          : String
  clientId      : String
  redirectUri   : String
  codeChallenge : String
  expiresAt     : Nat
  used          : Bool
  deriving Repr, DecidableEq

/-- Состояние refresh token в таблице `mcp_oauth_refresh_tokens`. -/
structure RefreshTokenState where
  token     : String
  clientId  : String
  expiresAt : Nat
  revoked   : Bool
  deriving Repr, DecidableEq

/-- Состояние access token в таблице `mcp_oauth_access_tokens`. -/
structure AccessTokenState where
  token     : String
  clientId  : String
  expiresAt : Nat
  revoked   : Bool
  deriving Repr, DecidableEq

inductive TokenError where
  | invalidGrant
  deriving Repr, DecidableEq, BEq

/-- Чистая модель обмена authorization code на `/token`:
    любая попытка обмена (в том числе с неверным `redirect_uri` или PKCE `code_verifier`)
    сжигает код (`used := true`), предотвращая повторное использование. -/
def exchangeAuthCode (pkceHash : String → String) (st : AuthCodeState)
    (clientId redirectUri verifier : String) (now : Nat) :
    AuthCodeState × Except TokenError Unit :=
  let burned := { st with used := true }
  if st.used || st.clientId != clientId || st.redirectUri != redirectUri ||
      now ≥ st.expiresAt || pkceHash verifier != st.codeChallenge then
    (burned, .error .invalidGrant)
  else
    (burned, .ok ())

/-- Чистая модель ротации refresh token: старый токен всегда отзывается. -/
def rotateRefreshToken (st : RefreshTokenState) (clientId : String) (now : Nat) :
    RefreshTokenState × Except TokenError Unit :=
  if st.revoked || st.clientId != clientId || now ≥ st.expiresAt then
    (st, .error .invalidGrant)
  else
    ({ st with revoked := true }, .ok ())

/-- Валидность access token при обращении к `/mcp`. -/
def isAccessValid (st : AccessTokenState) (now : Nat) : Bool :=
  !st.revoked && now < st.expiresAt

/-! ### Доказанные теоремы безопасности API и OAuth 2.1 -/

theorem prod_missing_origin_403 (rateAllowed : Bool) :
    evaluateProgressGuard true none rateAllowed = 403 := rfl

theorem prod_bad_origin_403 (inProd : Bool) (orig : String) (rateAllowed : Bool)
    (h : orig ≠ ALLOWED_ORIGIN) :
    evaluateProgressGuard inProd (some orig) rateAllowed = 403 := by
  have hb : (orig != ALLOWED_ORIGIN) = true := by simp [h]
  simp [evaluateProgressGuard, hb]

theorem rate_exceeded_429 :
    evaluateProgressGuard true (some ALLOWED_ORIGIN) false = 429 := by
  decide

theorem auth_code_single_use_after_failure
    (pkceHash : String → String) (st : AuthCodeState)
    (cid1 cid2 uri1 uri2 v1 v2 : String) (t1 t2 : Nat)
    (hbad : pkceHash v1 ≠ st.codeChallenge) :
    let (st', res1) := exchangeAuthCode pkceHash st cid1 uri1 v1 t1
    let (_, res2)   := exchangeAuthCode pkceHash st' cid2 uri2 v2 t2
    res1 = .error .invalidGrant ∧ res2 = .error .invalidGrant := by
  have hb : (pkceHash v1 != st.codeChallenge) = true := by simp [hbad]
  simp [exchangeAuthCode, hb]

theorem auth_code_rejects_wrong_redirect_uri
    (pkceHash : String → String) (st : AuthCodeState)
    (cid uri v : String) (now : Nat)
    (huri : st.redirectUri ≠ uri) :
    (exchangeAuthCode pkceHash st cid uri v now).2 = .error .invalidGrant := by
  have hb : (st.redirectUri != uri) = true := by simp [huri]
  simp [exchangeAuthCode, hb]

theorem auth_code_single_use_after_success
    (pkceHash : String → String) (st : AuthCodeState)
    (cid1 cid2 uri1 uri2 v1 v2 : String) (t1 t2 : Nat)
    (hok : (exchangeAuthCode pkceHash st cid1 uri1 v1 t1).2 = .ok ()) :
    let (st', _)  := exchangeAuthCode pkceHash st cid1 uri1 v1 t1
    let (_, res2) := exchangeAuthCode pkceHash st' cid2 uri2 v2 t2
    st'.used = true ∧ res2 = .error .invalidGrant := by
  unfold exchangeAuthCode at hok ⊢
  by_cases hbad : st.used || st.clientId != cid1 || st.redirectUri != uri1 ||
      t1 ≥ st.expiresAt || pkceHash v1 != st.codeChallenge
  · simp [hbad] at hok
  · simp [hbad]

theorem refresh_rotation_invalidates_old (st : RefreshTokenState) (cid1 cid2 : String) (t1 t2 : Nat)
    (hok : (rotateRefreshToken st cid1 t1).2 = .ok ()) :
    let (st', _)  := rotateRefreshToken st cid1 t1
    let (_, res2) := rotateRefreshToken st' cid2 t2
    st'.revoked = true ∧ res2 = .error .invalidGrant := by
  unfold rotateRefreshToken at hok ⊢
  by_cases hbad : st.revoked || st.clientId != cid1 || t1 ≥ st.expiresAt
  · simp [hbad] at hok
  · simp [hbad]

theorem revoked_access_rejected (st : AccessTokenState) (now : Nat)
    (h : st.revoked = true) :
    isAccessValid st now = false := by
  simp [isAccessValid, h]

end EestiSpec
