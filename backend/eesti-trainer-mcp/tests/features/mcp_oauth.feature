# language: ru
Функция: Удалённый MCP-сервер и OAuth 2.1
  MCP-сервер обслуживает discovery-документы OAuth 2.1, PKCE-авторизацию, обновление и отзыв токенов и защищает /mcp.

  Сценарий: Служба отвечает на health и отдаёт метаданные OAuth 2.1
    Когда я отправляю GET на MCP "/health"
    Тогда HTTP-ответ MCP равен 200
    Когда я отправляю GET на MCP "/.well-known/oauth-protected-resource"
    Тогда HTTP-ответ MCP равен 200
    И JSON-ответ MCP содержит непустые поля "resource, authorization_servers, bearer_methods_supported"
    Когда я отправляю GET на MCP "/.well-known/oauth-authorization-server"
    Тогда HTTP-ответ MCP равен 200
    И JSON-ответ MCP содержит непустые поля "authorization_endpoint, token_endpoint, registration_endpoint, revocation_endpoint"
    И сервер авторизации поддерживает PKCE "S256"

  Сценарий: Запрос к /mcp без токена отклоняется с WWW-Authenticate
    Когда я отправляю POST на "/mcp" без токена
    Тогда HTTP-ответ MCP равен 401
    И заголовок "www-authenticate" содержит "Bearer" и "resource_metadata"

  Сценарий: Неверный ключ доступа и неверный PKCE code_verifier отклоняются
    Дано зарегистрирован публичный OAuth-клиент
    Когда клиент отправляет форму "/authorize" с неверным ключом
    Тогда HTTP-ответ MCP равен 401
    Когда клиент отправляет форму "/authorize" с верным ключом и PKCE
    Тогда HTTP-ответ MCP равен 302
    И в редиректе есть authorization code и прежний state
    Когда клиент обменивает code на "/token" с неверным code_verifier
    Тогда HTTP-ответ MCP равен 400
    И ошибка OAuth равна "invalid_grant"
    Когда клиент повторно обменивает тот же code с верным code_verifier
    Тогда HTTP-ответ MCP равен 400
    И ошибка OAuth равна "invalid_grant"

  Сценарий: Полный поток OAuth 2.1 с регистрацией, PKCE, обновлением и отзывом токена
    Дано зарегистрирован публичный OAuth-клиент
    Когда клиент запрашивает страницу согласия "/authorize"
    Тогда HTTP-ответ MCP равен 200
    Когда клиент отправляет форму "/authorize" с верным ключом и PKCE
    Тогда HTTP-ответ MCP равен 302
    И в редиректе есть authorization code и прежний state
    Когда клиент обменивает code на "/token" с верным code_verifier
    Тогда HTTP-ответ MCP равен 200
    И выданы access_token и refresh_token
    Когда я открываю MCP-сессию с выданным OAuth-токеном и запрашиваю tools/list
    Тогда в списке инструментов MCP есть "dictionary_check, list_verbs, vocabulary_next, dictionary_add, dictionary_update"
    Когда клиент обновляет токен по текущему refresh_token
    Тогда HTTP-ответ MCP равен 200
    И выдана новая пара токенов
    Когда клиент повторно использует старый refresh_token
    Тогда HTTP-ответ MCP равен 400
    И ошибка OAuth равна "invalid_grant"
    Когда клиент отзывает текущий access_token через "/revoke"
    Тогда HTTP-ответ MCP равен 200
    Когда я отправляю MCP-запрос tools/list с отозванным access_token
    Тогда HTTP-ответ MCP равен 401
