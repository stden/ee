--
-- PostgreSQL database dump
--

\restrict Rpp0orSG6k4Hc6AE6AP1EOFPTdnkqU0MVYYDh8T91uolRL1O8fFy9dI5VPBBO64

-- Dumped from database version 18.6 (Ubuntu 18.6-1.pgdg26.04+2)
-- Dumped by pg_dump version 18.6 (Ubuntu 18.6-1.pgdg26.04+2)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Data for Name: answers; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.answers (id, word, answer, correct, answered_at) FROM stdin;
4	ujuma	ujuma	t	2026-10-29 16:00:38.901877+01
5	ujuda	ujuda	t	2026-10-29 16:00:38.947525+01
6	ujun	ujun	t	2026-10-29 16:00:38.997629+01
7	tort	tort	t	2026-10-29 16:02:07.478857+01
8	tordid	tortid	f	2026-10-29 16:02:07.559171+01
9	sinine	sinised	f	2026-10-29 16:05:53.108652+01
10	oranž	orange	f	2026-10-29 16:05:59.124828+01
11	roosa	roosa	t	2026-10-29 16:06:07.342634+01
12	valge	valge	t	2026-10-29 16:06:18.623594+01
13	hall	grey	f	2026-10-29 16:07:57.12157+01
14	tõlkisin	tõlksin	f	2026-10-29 16:09:07.896139+01
15	tõlkis	tõlksin	f	2026-10-29 16:09:07.942119+01
16	kapp	kapp	t	2026-10-29 16:09:44.802537+01
17	kapid	kapid	t	2026-10-29 16:09:44.846493+01
18	kukk	kook	f	2026-10-29 16:10:05.881008+01
19	kuked	kookid	f	2026-10-29 16:10:05.925775+01
20	nuga	nuga	t	2026-10-29 16:10:19.617876+01
21	noad	noad	t	2026-10-29 16:10:19.669994+01
22	kurk	kurk	t	2026-10-29 16:10:34.666627+01
23	kurgid	kurgid	t	2026-10-29 16:10:34.714333+01
24	ootama	ootama	t	2026-10-29 16:41:40.294283+01
25	oodata	ootada	f	2026-10-29 16:41:40.339677+01
26	ootan	ootan	t	2026-10-29 16:41:40.384165+01
27	käima	lähema	f	2026-10-29 16:42:07.53952+01
28	käia	läheda	f	2026-10-29 16:42:07.606035+01
29	käin	lähen	f	2026-10-29 16:42:07.653342+01
30	õppima	õpima	f	2026-10-29 16:42:27.843949+01
31	õppida	õpida	f	2026-10-29 16:42:27.888656+01
32	õpin	õpin	t	2026-10-29 16:42:27.928917+01
33	kümme	kumme	f	2026-10-29 17:13:06.451529+01
34	üheksakümmend	üheksakummend	f	2026-10-29 17:13:25.38223+01
35	seitseteist	seitseteist	t	2026-10-29 17:19:17.885438+01
36	ära parem paku	õõõää	f	2026-10-30 08:09:13.707005+01
37	helesinine	sinine	f	2026-10-30 08:19:44.609206+01
38	sinine	sinine	t	2026-10-30 08:19:50.748302+01
39	roosa	rooza	f	2026-10-30 08:20:23.675553+01
40	kollane	kollanine	f	2026-10-30 08:20:37.713761+01
41	punane	punane	t	2026-10-30 08:20:46.300638+01
42	roheline	roheline	t	2026-10-30 08:20:58.093197+01
43	oranž	oranže	f	2026-10-30 08:21:08.591818+01
44	lugema	lugema	t	2026-11-03 18:36:46.326718+01
45	lugeda	lugeda	t	2026-11-03 18:36:46.3737+01
46	loen	loen	t	2026-11-03 18:36:46.419998+01
47	rääkima	räägima	f	2026-11-03 18:37:09.509807+01
48	rääkida	räägida	f	2026-11-03 18:37:09.556958+01
49	räägin	räägin	t	2026-11-03 18:37:09.601006+01
50	kurk	kurk	t	2026-11-03 18:38:14.325891+01
51	kurgid	kurgid	t	2026-11-03 18:38:14.377377+01
52	tekk	tekk	t	2026-11-03 18:40:34.235335+01
53	tekid	tekid	t	2026-11-03 18:40:34.31578+01
54	pidu	pidu	t	2026-11-03 18:40:44.312063+01
55	peod	peod	t	2026-11-03 18:40:44.359875+01
\.


--
-- Data for Name: b1_themes; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.b1_themes (id, theme, ru, translation) FROM stdin;
1	Isik ja perekond	Человек и семья	Personal information and family
2	Kodu ja eluase	Дом и жильё	Home and housing
3	Igapäevaelu ja aeg	Повседневная жизнь и время	Daily life and time
4	Vaba aeg ja harrastused	Свободное время и увлечения	Leisure and hobbies
5	Reisimine ja transport	Путешествия и транспорт	Travel and transport
6	Suhted ja suhtlemine	Отношения и общение	Relationships and communication
7	Tervis ja heaolu	Здоровье и самочувствие	Health and well-being
8	Haridus ja õppimine	Образование и учёба	Education and learning
9	Töö ja elukutse	Работа и профессия	Work and profession
10	Sisseostud ja teenused	Покупки и услуги	Shopping and services
11	Toit ja jook	Еда и напитки	Food and drink
12	Keskkond, loodus ja ilm	Окружающая среда, природа и погода	Environment, nature and weather
13	Keel, kultuur ja meedia	Язык, культура и СМИ	Language, culture and media
14	Riik ja ametiasutused	Государство и учреждения	State and institutions
15	Üldsõnavara	Общая лексика	General vocabulary
\.


--
-- Data for Name: b1_words; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.b1_words (id, theme_id, word, translation, ru) FROM stdin;
1	1	välimus	appearance	внешность
2	1	välja nägema	to look (like)	выглядеть
3	1	sarnanema	to resemble	быть похожим
4	1	keskmist kasvu	of medium height	среднего роста
5	1	sale	slim	стройный
6	1	lokkis	curly	кудрявый
7	1	habe	beard	борода
8	1	iseloom	character	характер
9	1	kirjeldama	to describe	описывать
10	1	käituma	to behave	вести себя
11	1	aus	honest	честный
12	1	kannatlik	patient	терпеливый
13	1	häbelik	shy	застенчивый
14	1	seltskondlik	sociable	общительный
15	1	enesekindel	self-confident	уверенный в себе
16	1	töökas	hard-working	трудолюбивый
17	1	helde	generous	щедрый
18	1	abivalmis	helpful	отзывчивый
19	1	usaldusväärne	reliable	надёжный
20	1	täiskasvanu	adult	взрослый
21	1	teismeline	teenager	подросток
22	1	eakas	elderly	пожилой
23	1	lapsepõlv	childhood	детство
24	1	põlvkond	generation	поколение
25	1	üles kasvama	to grow up	вырасти
26	1	perekonnaseis	marital status	семейное положение
27	1	vallaline	single, unmarried	холостой / незамужняя
28	1	abielus	married	женат / замужем
29	1	abielluma	to get married	вступить в брак
30	1	lahutatud	divorced	разведённый
31	1	lesk	widow, widower	вдова, вдовец
32	1	elukaaslane	life partner	спутник жизни, партнёр
33	1	vabaabielu	common-law marriage	гражданский брак
34	1	lahku minema	to break up, separate	расстаться
35	1	sugulane	relative	родственник
36	1	nõbu	cousin	двоюродный брат / сестра
37	1	ämm	mother-in-law	свекровь, тёща
38	1	äi	father-in-law	свёкор, тесть
39	1	väimees	son-in-law	зять
40	1	kasuema	stepmother	мачеха
41	1	kasvatama	to raise, bring up	воспитывать
42	1	hoolitsema	to take care of	заботиться
43	1	läbi saama	to get along	ладить
44	1	tülitsema	to quarrel	ссориться
45	1	elulugu	biography	биография
46	1	päritolu	origin	происхождение
47	1	kodakondsus	citizenship	гражданство
48	1	mälestus	memory, recollection	воспоминание
49	1	sündmus	event	событие
50	1	pensionile jääma	to retire	выйти на пенсию
51	2	eluase	housing, dwelling	жильё
52	2	kortermaja	apartment building	многоквартирный дом
53	2	eramu	detached house	частный дом
54	2	ridaelamu	terraced house	таунхаус, рядный дом
55	2	trepikoda	stairwell	подъезд, лестничная клетка
56	2	pööning	attic	чердак
57	2	panipaik	storage room	кладовая
58	2	planeering	layout, floor plan	планировка
59	2	asukoht	location	местоположение
60	2	seisukord	condition	состояние
61	2	avar	spacious	просторный
62	2	hubane	cosy	уютный
63	2	möbleeritud	furnished	меблированный
64	2	renoveeritud	renovated	отремонтированный
65	2	niiske	damp	сырой, влажный
66	2	sisustus	furnishings, interior	обстановка, интерьер
67	2	sisustama	to furnish	обставлять
68	2	riidekapp	wardrobe	платяной шкаф
69	2	kodumasin	household appliance	бытовой прибор
70	2	nõudepesumasin	dishwasher	посудомоечная машина
71	2	tolmuimeja	vacuum cleaner	пылесос
72	2	üürima	to rent	снимать, арендовать
73	2	välja üürima	to rent out	сдавать в аренду
74	2	üür	rent	арендная плата
75	2	üürnik	tenant	квартиросъёмщик, арендатор
76	2	üürileandja	landlord	арендодатель
77	2	üürileping	tenancy agreement	договор аренды
78	2	tagatisraha	security deposit	залог (депозит при аренде)
79	2	kinnisvara	real estate	недвижимость
80	2	kinnisvaramaakler	estate agent	риелтор
81	2	lepingut sõlmima	to conclude a contract	заключать договор
82	2	sisse kolima	to move in	въезжать
83	2	kodulaen	mortgage, home loan	ипотека
84	2	kommunaalkulud	utility costs	коммунальные расходы
85	2	küte	heating	отопление
86	2	arvet tasuma	to pay a bill	оплачивать счёт
87	2	näit	meter reading	показание счётчика
88	2	korteriühistu	apartment association	квартирное товарищество
89	2	remontima	to renovate, to repair	ремонтировать
90	2	parandama	to fix	чинить
91	2	katki minema	to break down	ломаться
92	2	lekkima	to leak	протекать
93	2	torumees	plumber	сантехник
94	2	paigaldama	to install	устанавливать
95	2	müra	noise	шум
96	2	kaebama	to complain	жаловаться
97	2	öörahu	night-time quiet	ночная тишина
98	2	kodukord	house rules	правила внутреннего распорядка
99	2	läbi saama	to get along	ладить
100	3	päevakava	daily schedule	распорядок дня
101	3	harjumus	habit	привычка
102	3	äratuskell	alarm clock	будильник
103	3	unine	sleepy	сонный
104	3	kiirustama	to hurry	спешить
105	3	hiljaks jääma	to be late	опаздывать
106	3	jõudma	to make it in time	успевать
107	3	lõõgastuma	to relax	расслабляться
108	3	igapäevane	everyday, daily	повседневный
109	3	hommikuti	in the mornings	по утрам
110	3	majapidamine	housekeeping	домашнее хозяйство
111	3	kohustus	duty, obligation	обязанность
112	3	koristama	to clean, to tidy up	убирать
113	3	tolmuimeja	vacuum cleaner	пылесос
114	3	tolmu võtma	to dust	вытирать пыль
115	3	pesumasin	washing machine	стиральная машина
116	3	triikima	to iron	гладить
117	3	nõudepesumasin	dishwasher	посудомоечная машина
118	3	nõusid pesema	to wash the dishes	мыть посуду
119	3	prügi välja viima	to take out the rubbish	выносить мусор
120	3	sisseoste tegema	to do the shopping	делать покупки
121	3	ajakava	schedule, timetable	расписание
122	3	tähtaeg	deadline	срок
123	3	ajavahemik	period of time	промежуток времени
124	3	ööpäev	24 hours, day and night	сутки
125	3	keskpäev	noon	полдень
126	3	õhtupoolik	afternoon	вторая половина дня
127	3	kestma	to last	длиться
128	3	mööduma	to pass (of time)	проходить (о времени)
129	3	veetma	to spend (time)	проводить (время)
130	3	edasi lükkama	to postpone	откладывать
131	3	ära jätma	to cancel	отменять
132	3	kokku leppima	to agree on, to arrange	договариваться
133	3	täpne	punctual, precise	точный
134	3	õigel ajal	on time	вовремя
135	3	varajane	early	ранний
136	3	hiline	late	поздний
137	3	ajutine	temporary	временный
138	3	praegune	current	нынешний
139	3	argipäev	weekday	будний день
140	3	riigipüha	public holiday	государственный праздник
141	3	tähtpäev	anniversary, special date	знаменательная дата
142	3	aastakümme	decade	десятилетие
143	3	kord nädalas	once a week	раз в неделю
144	3	igakuine	monthly	ежемесячный
145	3	iga-aastane	annual	ежегодный
146	3	regulaarselt	regularly	регулярно
147	3	aeg-ajalt	from time to time	время от времени
148	3	hiljuti	recently	недавно
149	3	edaspidi	from now on	впредь
150	4	harrastus	hobby	увлечение
151	4	meelelahutus	entertainment	развлечение
152	4	huviring	hobby club	кружок
153	4	üritus	event	мероприятие
154	4	tegelema	to be engaged in	заниматься
155	4	huvi tundma	to be interested in	интересоваться
156	4	osalema	to take part	участвовать
157	4	treenima	to train	тренироваться
158	4	võistlus	competition	соревнование
159	4	võistkond	team (sports)	команда (спортивная)
160	4	spordiala	sport (discipline)	вид спорта
161	4	võitma	to win	побеждать
162	4	kaotama	to lose	проигрывать
163	4	kaasa elama	to root for (a team)	болеть (за команду)
164	4	matkama	to hike	ходить в поход
165	4	esinema	to perform	выступать
166	4	pilli mängima	to play an instrument	играть на инструменте
167	4	koor	choir	хор
168	4	laulupidu	song festival	певческий праздник
169	4	publik	audience	публика
170	4	dokumentaalfilm	documentary	документальный фильм
171	4	põnevik	thriller	триллер
172	4	seriaal	TV series	сериал
173	4	etendus	performance (stage)	спектакль
174	4	näitleja	actor	актёр
175	4	kirjanik	writer	писатель
176	4	romaan	novel	роман
177	4	luuletus	poem	стихотворение
178	4	peategelane	main character	главный герой
179	4	tähistama	to celebrate	праздновать
180	4	riigipüha	public holiday	государственный праздник
181	4	traditsioon	tradition	традиция
182	4	kutse	invitation	приглашение
183	4	külla minema	to go visiting	идти в гости
184	4	puhkepäev	day off	выходной день
185	4	väljasõit	outing	вылазка, выезд
186	4	suvila	summer cottage	дача
187	4	grillima	to grill	жарить на гриле
188	4	seenel käima	to go mushrooming	ходить за грибами
189	4	lauamäng	board game	настольная игра
190	4	käsitöö	handicraft	рукоделие
191	4	pildistama	to take photos	фотографировать
192	4	näitus	exhibition	выставка
193	4	lõõgastuma	to relax	расслабляться
194	4	nautima	to enjoy	наслаждаться
195	4	põnev	exciting	захватывающий
196	4	andekas	talented	талантливый
197	4	loominguline	creative	творческий
198	4	regulaarselt	regularly	регулярно
199	5	edasi-tagasipilet	return ticket	билет туда и обратно
200	5	piletikassa	ticket office	билетная касса
201	5	soodustus	concession, discount	льгота, скидка
202	5	kehtiv	valid	действительный
203	5	broneerima	to book	бронировать
204	5	tühistama	to cancel	отменять
205	5	sõiduplaan	timetable	расписание
206	5	lõpp-peatus	terminus	конечная остановка
207	5	perroon	platform	перрон
208	5	reisija	passenger	пассажир
209	5	väljuma	to depart	отправляться
210	5	hilinema	to be late	опаздывать
211	5	ümber istuma	to change (trains, buses)	пересаживаться
212	5	maha jääma	to miss (a bus, train)	не успеть на (автобус, поезд)
213	5	lend	flight	полёт, авиарейс
214	5	pardakaart	boarding pass	посадочный талон
215	5	käsipagas	hand luggage	ручная кладь
216	5	sihtkoht	destination	пункт назначения
217	5	maanduma	to land	приземляться
218	5	õhku tõusma	to take off	взлетать
219	5	majutus	accommodation	проживание
220	5	vastuvõtt	reception	ресепшен
221	5	ööbima	to stay overnight	ночевать
222	5	hõivatud	occupied	занятый
223	5	reisikindlustus	travel insurance	туристическая страховка
224	5	vaatamisväärsus	sight, tourist attraction	достопримечательность
225	5	ühistransport	public transport	общественный транспорт
226	5	liiklus	traffic	дорожное движение
227	5	ummik	traffic jam	пробка (на дороге)
228	5	liiklusõnnetus	road accident	ДТП
229	5	foor	traffic lights	светофор
230	5	ristmik	crossroads	перекрёсток
231	5	jalakäija	pedestrian	пешеход
232	5	juhiluba	driving licence	водительские права
233	5	praam	ferry	паром
234	5	parkima	to park	парковаться
235	5	rentima	to rent	арендовать
236	5	ohtlik	dangerous	опасный
237	5	turvaline	safe	безопасный
238	5	suund	direction	направление
239	5	orienteeruma	to find one's way	ориентироваться
240	5	ära eksima	to get lost	заблудиться
241	5	pöörama	to turn	поворачивать
242	5	teed küsima	to ask the way	спрашивать дорогу
243	5	kohale jõudma	to get there	добраться
244	5	väljapääs	exit	выход
245	5	lähim	nearest	ближайший
246	5	jalgsi	on foot	пешком
247	5	õigel ajal	on time	вовремя
248	6	sõprus	friendship	дружба
249	6	sõbralik	friendly	дружелюбный
250	6	suhe	relationship	отношения
251	6	suhtlema	to communicate	общаться
252	6	usaldama	to trust	доверять
253	6	usaldusväärne	trustworthy	надёжный
254	6	lähedane	close	близкий
255	6	toetama	to support	поддерживать
256	6	austama	to respect	уважать
257	6	tülitsema	to quarrel	ссориться
258	6	ära leppima	to make up	мириться
259	6	solvama	to offend	обижать
260	6	seltsiv	sociable	общительный
261	6	aus	honest	честный
262	6	tutvuma	to get acquainted	знакомиться
263	6	tutvustama	to introduce	знакомить
264	6	tuttav	acquaintance	знакомый
265	6	mulje	impression	впечатление
266	6	vestlema	to converse	беседовать
267	6	juttu ajama	to chat	болтать
268	6	ühendust võtma	to get in touch	связаться
269	6	kutse	invitation	приглашение
270	6	kutsuma	to invite	приглашать
271	6	külaline	guest	гость
272	6	külas käima	to visit	ходить в гости
273	6	külalislahke	hospitable	гостеприимный
274	6	vastu võtma	to accept	принимать
275	6	arvamus	opinion	мнение
276	6	minu arvates	in my opinion	по-моему
277	6	seisukoht	point of view	точка зрения
278	6	ettepanek	suggestion	предложение
279	6	soovitama	to recommend	рекомендовать
280	6	arutama	to discuss	обсуждать
281	6	veenma	to convince	убеждать
282	6	ausalt öeldes	to be honest	честно говоря
283	6	nõustuma	to agree	соглашаться
284	6	kokku leppima	to agree on	договариваться
285	6	vaidlema	to argue	спорить
286	6	vastu vaidlema	to object	возражать
287	6	keelduma	to refuse	отказываться
288	6	eriarvamus	dissenting opinion	особое мнение
289	6	vabandama	to apologize	извиняться
290	6	andeks paluma	to ask for forgiveness	просить прощения
291	6	andeks andma	to forgive	прощать
292	6	kahetsema	to regret	сожалеть
293	6	süüdi olema	to be guilty	быть виноватым
294	6	tänama	to thank	благодарить
295	6	tänulik	grateful	благодарный
296	6	kiitma	to praise	хвалить
297	6	viisakas	polite	вежливый
298	7	kurk	throat	горло
299	7	kõht	stomach	живот
300	7	selg	back (body part)	спина
301	7	süda	heart	сердце
302	7	nahk	skin	кожа
303	7	lihas	muscle	мышца
304	7	külmetus	common cold	простуда
305	7	palavik	fever	жар (температура)
306	7	köha	cough	кашель
307	7	nohu	runny nose	насморк
308	7	peavalu	headache	головная боль
309	7	põletik	inflammation	воспаление
310	7	vigastus	injury	травма
311	7	iiveldus	nausea	тошнота
312	7	vererõhk	blood pressure	кровяное давление
313	7	perearst	family doctor	семейный врач
314	7	kiirabi	ambulance	скорая помощь
315	7	vastuvõtt	appointment (with a doctor)	приём (у врача)
316	7	haigusleht	sick leave certificate	больничный лист
317	7	saatekiri	referral	направление (к врачу)
318	7	ravikindlustus	health insurance	медицинская страховка
319	7	ravim	medicine	лекарство
320	7	retsept	prescription	рецепт
321	7	tablett	tablet	таблетка
322	7	salv	ointment	мазь
323	7	valuvaigisti	painkiller	обезболивающее
324	7	kõrvaltoime	side effect	побочный эффект
325	7	eluviis	lifestyle	образ жизни
326	7	toitumine	nutrition	питание
327	7	liikumine	movement (physical activity)	движение (физическая активность)
328	7	enesetunne	how one feels	самочувствие
329	7	harjumus	habit	привычка
330	7	valutama	to ache	болеть (о части тела)
331	7	haigestuma	to fall ill	заболеть
332	7	paranema	to recover	выздоравливать
333	7	aevastama	to sneeze	чихать
334	7	ravima	to treat	лечить
335	7	nakatuma	to get infected	заразиться
336	7	kaebama	to complain	жаловаться
337	7	lõõgastuma	to relax	расслабляться
338	7	läbi vaatama	to examine (a patient)	осматривать (пациента)
339	7	hoolitsema	to take care of	заботиться
340	7	tervislik	healthy (good for health)	здоровый (полезный для здоровья)
341	7	nõrk	weak	слабый
342	7	nakkav	contagious	заразный
343	7	kahjulik	harmful	вредный
344	7	kasulik	useful (beneficial)	полезный
345	7	paistes	swollen	опухший
346	7	regulaarselt	regularly	регулярно
347	7	piisavalt	enough	достаточно
348	8	haridus	education	образование
349	8	keskharidus	secondary education	среднее образование
350	8	kõrgharidus	higher education	высшее образование
351	8	põhikool	basic school	основная школа
352	8	gümnaasium	upper secondary school	гимназия
353	8	kutsekool	vocational school	профессиональное училище
354	8	üliõpilane	university student	студент
355	8	õppejõud	lecturer	преподаватель вуза
356	8	loeng	lecture	лекция
357	8	eriala	speciality, major	специальность
358	8	õpingud	studies	учёба
359	8	koolitus	training course	обучение, курсы
360	8	keelekursus	language course	языковой курс
361	8	õppeaine	school subject	учебный предмет
362	8	tunniplaan	timetable	расписание занятий
363	8	klassijuhataja	class teacher	классный руководитель
364	8	kontrolltöö	test	контрольная работа
365	8	riigieksam	state exam	государственный экзамен
366	8	tasemeeksam	proficiency exam	экзамен на уровень языка
367	8	hinne	grade, mark	оценка
368	8	tunnistus	certificate, school report	свидетельство, табель
369	8	lõputöö	final thesis	выпускная работа
370	8	kodutöö	homework	домашнее задание
371	8	õpik	textbook	учебник
372	8	oskus	skill	навык, умение
373	8	stipendium	scholarship	стипендия
374	8	omandama	to acquire	приобретать, усваивать
375	8	sooritama	to pass, to take (an exam)	сдавать (экзамен)
376	8	läbi kukkuma	to fail (an exam)	провалиться (на экзамене)
377	8	harjutama	to practise	упражняться
378	8	kordama	to revise, to repeat	повторять
379	8	meelde jätma	to memorise	запоминать
380	8	pähe õppima	to learn by heart	учить наизусть
381	8	keskenduma	to concentrate	сосредотачиваться
382	8	valmistuma	to prepare	готовиться
383	8	ülikooli astuma	to enter university	поступать в университет
384	8	edasi õppima	to continue studying	учиться дальше
385	8	hindama	to assess, to grade	оценивать
386	8	puuduma	to be absent	отсутствовать
387	8	katkestama	to drop out, to interrupt	прерывать, бросать (учёбу)
388	8	ennast täiendama	to upgrade one's skills	повышать квалификацию
389	8	kohustuslik	compulsory	обязательный
390	8	vabatahtlik	optional, voluntary	добровольный
391	8	andekas	talented	одарённый
392	8	hoolas	diligent	прилежный
393	8	haritud	educated	образованный
394	8	nõudlik	demanding	требовательный
395	8	tasuline	paid, fee-based	платный
396	8	iseseisvalt	independently	самостоятельно
397	8	tähelepanelikult	attentively	внимательно
398	9	ametikoht	position, post	должность
399	9	tööandja	employer	работодатель
400	9	töötaja	employee	работник
401	9	ülemus	boss	начальник
402	9	ettevõtja	entrepreneur	предприниматель
403	9	töökaaslane	co-worker	коллега по работе
404	9	meeskond	team	команда
405	9	ettevõte	company	предприятие
406	9	osakond	department	отдел
407	9	töögraafik	work schedule	график работы
408	9	kaugtöö	remote work	удалённая работа
409	9	töökuulutus	job advertisement	объявление о вакансии
410	9	vaba töökoht	vacancy	вакансия
411	9	elulookirjeldus	CV, résumé	резюме
412	9	motivatsioonikiri	cover letter	мотивационное письмо
413	9	töövestlus	job interview	собеседование
414	9	töökogemus	work experience	опыт работы
415	9	tööleping	employment contract	трудовой договор
416	9	katseaeg	probation period	испытательный срок
417	9	töötasu	pay, wages	заработная плата
418	9	brutopalk	gross salary	зарплата брутто
419	9	netopalk	net salary	зарплата нетто
420	9	palgatõus	pay rise	повышение зарплаты
421	9	tööülesanne	work task	рабочее задание
422	9	kohustus	duty, obligation	обязанность
423	9	vastutus	responsibility	ответственность
424	9	tähtaeg	deadline	срок сдачи
425	9	ületunnitöö	overtime	сверхурочная работа
426	9	haigusleht	sick leave	больничный лист
427	9	lahkumisavaldus	resignation letter	заявление об увольнении
428	9	koolitus	training	обучение, курсы
429	9	töötu	unemployed	безработный
430	9	kandideerima	to apply (for a job)	подавать заявку на должность
431	9	tööle võtma	to hire	нанимать на работу
432	9	tööle asuma	to start a job	приступать к работе
433	9	vastutama	to be responsible (for)	отвечать (за)
434	9	juhtima	to manage, to lead	руководить
435	9	teenindama	to serve (customers)	обслуживать
436	9	edutama	to promote	повышать в должности
437	9	vallandama	to fire, to dismiss	увольнять
438	9	koondama	to lay off	сокращать (штат)
439	9	töölt lahkuma	to quit a job	уходить с работы
440	9	pensionile jääma	to retire	выходить на пенсию
441	9	kogenud	experienced	опытный
442	9	töökas	hard-working	трудолюбивый
443	9	kohusetundlik	conscientious	добросовестный
444	9	usaldusväärne	reliable	надёжный
445	9	paindlik	flexible	гибкий
446	9	pingeline	tense, stressful	напряжённый
447	9	tähtajaline	fixed-term	срочный (о договоре)
448	10	kauplus	store	магазин
449	10	kaubanduskeskus	shopping centre	торговый центр
450	10	kaup	goods	товар
451	10	lahtiolekuaeg	opening hours	часы работы
452	10	tellima	to order	заказывать
453	10	soovitama	to recommend	рекомендовать
454	10	hinnakiri	price list	прайс-лист
455	10	kulutama	to spend	тратить
456	10	säästma	to save	экономить
457	10	soodustus	concession, discount	льгота, скидка
458	10	allahindlus	discount, sale	скидка, распродажа
459	10	kliendikaart	loyalty card	карта клиента
460	10	sularaha	cash	наличные
461	10	kaardiga maksma	to pay by card	платить картой
462	10	makse	payment	платёж
463	10	kviitung	receipt	квитанция
464	10	järelmaks	instalment plan	рассрочка
465	10	garantii	warranty	гарантия
466	10	tagastama	to return	возвращать
467	10	ümber vahetama	to exchange	обменивать
468	10	kaebus	complaint	жалоба
469	10	rõivas	garment, clothing	одежда
470	10	proovikabiin	fitting room	примерочная
471	10	moodne	fashionable	модный
472	10	kvaliteetne	high-quality	качественный
473	10	selga proovima	to try on	примерять
474	10	sobima	to suit	подходить
475	10	suurus	size	размер
476	10	paras	just right (size)	впору
477	10	kitsas	tight	тесный
478	10	avar	roomy, loose	просторный
479	10	pangakonto	bank account	банковский счёт
480	10	sularahaautomaat	ATM	банкомат
481	10	ülekanne	transfer	перевод
482	10	raha välja võtma	to withdraw money	снимать деньги
483	10	laen	loan	кредит
484	10	intress	interest (on a loan)	проценты
485	10	postkontor	post office	почтовое отделение
486	10	postmark	stamp	почтовая марка
487	10	pakiautomaat	parcel locker	почтомат
488	10	saatja	sender	отправитель
489	10	saaja	recipient	получатель
490	10	kätte saama	to receive	получать
491	10	juuksur	hairdresser	парикмахер
492	10	soeng	hairstyle	причёска
493	10	aega kinni panema	to book an appointment	записаться на приём
494	10	teenus	service	услуга
495	10	parandama	to repair	чинить
496	11	toiduaine	foodstuff	продукт питания
497	11	koostisosa	ingredient	ингредиент
498	11	maitseaine	spice, seasoning	приправа
499	11	hakkliha	minced meat	фарш
500	11	hapukoor	sour cream	сметана
501	11	kohupiim	curd, cottage cheese	творог
502	11	karastusjook	soft drink	прохладительный напиток
503	11	toidukord	meal	приём пищи
504	11	eelroog	starter	закуска
505	11	pearoog	main course	основное блюдо
506	11	magustoit	dessert	десерт
507	11	päevapraad	dish of the day	блюдо дня
508	11	lisand	side dish	гарнир
509	11	küpsetis	pastry, baked goods	выпечка
510	11	vahepala	snack	перекус
511	11	kiirtoit	fast food	фастфуд
512	11	taimetoitlane	vegetarian	вегетарианец
513	11	portsjon	portion	порция
514	11	söögikoht	eatery	заведение общепита
515	11	ettekandja	waiter	официант
516	11	jootraha	tip	чаевые
517	11	tellima	to order	заказывать
518	11	lauda broneerima	to book a table	бронировать столик
519	11	soovitama	to recommend	рекомендовать
520	11	valmistama	to prepare	готовить
521	11	küpsetama	to bake	печь
522	11	praadima	to fry	жарить
523	11	keetma	to boil	варить
524	11	hautama	to stew	тушить
525	11	koorima	to peel	чистить (от кожуры)
526	11	hakkima	to chop	мелко нарезать
527	11	maitsestama	to season	приправлять
528	11	serveerima	to serve	подавать (на стол)
529	11	külmutama	to freeze	замораживать
530	11	kõrbema	to burn (of food)	подгорать
531	11	maitsma	to taste (try)	пробовать на вкус
532	11	maitsema	to taste (of); to be to one's liking	нравиться (о еде); иметь вкус
533	11	riknema	to go bad	портиться
534	11	vürtsikas	spicy	пряный, острый
535	11	mõru	bitter	горький
536	11	mahlane	juicy	сочный
537	11	krõbe	crispy	хрустящий
538	11	toores	raw	сырой
539	11	küps	ripe; cooked (done)	спелый; готовый (о еде)
540	11	rasvane	fatty	жирный
541	11	lahja	low-fat	нежирный
542	11	maitsetu	bland	безвкусный
543	11	kange	strong (of coffee, drinks)	крепкий (о кофе, напитках)
544	11	gaseeritud	sparkling	газированный
545	11	kõlblik kuni	use by	годен до
546	12	ilmateade	weather forecast	прогноз погоды
547	12	aastaaeg	season (of the year)	время года
548	12	äike	thunderstorm	гроза
549	12	udu	fog	туман
550	12	lörts	sleet	мокрый снег
551	12	pakane	hard frost	мороз
552	12	vikerkaar	rainbow	радуга
553	12	niiske	damp, humid	влажный, сырой
554	12	jahe	cool, chilly	прохладный
555	12	libe	slippery	скользкий
556	12	muutlik	changeable	переменчивый
557	12	selgima	to clear up	проясняться
558	12	sulama	to melt, to thaw	таять
559	12	metsloom	wild animal	дикое животное
560	12	putukas	insect	насекомое
561	12	puuk	tick	клещ
562	12	rändlind	migratory bird	перелётная птица
563	12	põder	elk, moose	лось
564	12	hüljes	seal	тюлень
565	12	liik	species	вид (животных, растений)
566	12	taim	plant	растение
567	12	põõsas	bush, shrub	куст
568	12	õitsema	to bloom	цвести
569	12	istutama	to plant	сажать (растения)
570	12	korjama	to pick, to gather	собирать (ягоды, грибы)
571	12	saak	harvest, crop	урожай
572	12	maastik	landscape	ландшафт, местность
573	12	rannik	coast	побережье
574	12	raba	bog	болото
575	12	oja	stream, brook	ручей
576	12	küngas	hill	холм
577	12	matkarada	hiking trail	туристическая тропа
578	12	rahvuspark	national park	национальный парк
579	12	keskkond	environment	окружающая среда
580	12	keskkonnasõbralik	environmentally friendly	экологичный
581	12	looduskaitse	nature conservation	охрана природы
582	12	reostus	pollution	загрязнение
583	12	reostama	to pollute	загрязнять
584	12	sorteerima	to sort (waste)	сортировать (мусор)
585	12	taaskasutama	to reuse, to recycle	перерабатывать, использовать повторно
586	12	pakend	packaging	упаковка
587	12	kliimamuutus	climate change	изменение климата
588	12	taastuvenergia	renewable energy	возобновляемая энергия
589	12	säästma	to save, to conserve	беречь, экономить
590	12	maapiirkond	rural area	сельская местность
591	12	äärelinn	suburb	пригород
592	12	põllumajandus	agriculture	сельское хозяйство
593	12	ummik	traffic jam	пробка (дорожная)
594	12	müra	noise	шум
595	12	rahvarohke	crowded	многолюдный
596	13	emakeel	mother tongue	родной язык
597	13	võõrkeel	foreign language	иностранный язык
598	13	riigikeel	official language	государственный язык
599	13	keeleoskus	language proficiency	владение языком
600	13	sõnavara	vocabulary	словарный запас
601	13	hääldus	pronunciation	произношение
602	13	kakskeelne	bilingual	двуязычный
603	13	tõlkima	to translate	переводить
604	13	suhtlema	to communicate	общаться
605	13	väljendama	to express	выражать
606	13	sujuvalt	smoothly; fluently	плавно; бегло
607	13	komme	custom	обычай
608	13	tähtpäev	special day, anniversary	памятная дата
609	13	riigipüha	public holiday	государственный праздник
610	13	tähistama	to celebrate	отмечать (праздник)
611	13	rahvatants	folk dance	народный танец
612	13	laulupidu	song festival	певческий праздник
613	13	rahvuslik	national	национальный
614	13	ajakirjanik	journalist	журналист
615	13	artikkel	article	статья
616	13	pealkiri	headline	заголовок
617	13	intervjuu	interview	интервью
618	13	allikas	source	источник
619	13	usaldusväärne	reliable	достоверный, надёжный
620	13	avaldama	to publish	публиковать
621	13	ilmuma	to come out, to be published	выходить (в печати)
622	13	teatama	to inform, to report	сообщать
623	13	mõjutama	to influence	влиять
624	13	jälgima	to follow (news), to monitor	следить (за)
625	13	saade	programme, show	передача
626	13	saatejuht	presenter, host	ведущий
627	13	otseülekanne	live broadcast	прямая трансляция
628	13	meelelahutus	entertainment	развлечение
629	13	veebileht	web page	веб-страница
630	13	sotsiaalmeedia	social media	социальные сети
631	13	kasutaja	user	пользователь
632	13	turvaline	safe, secure	безопасный
633	13	alla laadima	to download	скачивать
634	13	jagama	to share	делиться
635	13	sisse logima	to log in	входить в систему
636	13	levi	network coverage	связь (покрытие сети)
637	13	vastamata kõne	missed call	пропущенный звонок
638	13	kättesaadav	reachable, available	доступный (на связи)
639	13	tagasi helistama	to call back	перезвонить
640	13	ühendust võtma	to get in touch	связаться
641	13	kuulutus	advertisement, classified ad	объявление
642	13	teadaanne	announcement	извещение
643	13	lisainfo	further information	дополнительная информация
644	13	kehtima	to be valid	действовать (быть в силе)
645	13	toimuma	to take place	состояться
646	14	isikutunnistus	ID card	удостоверение личности
647	14	tõend	certificate	справка
648	14	allkiri	signature	подпись
649	14	allkirjastama	to sign	подписывать
650	14	kehtima	to be valid	быть действительным
651	14	aegunud	expired	просроченный
652	14	pikendama	to extend	продлевать
653	14	tähtaeg	deadline	срок
654	14	elamisluba	residence permit	вид на жительство
655	14	kodakondsus	citizenship	гражданство
656	14	kodanik	citizen	гражданин
657	14	välismaalane	foreigner	иностранец
658	14	tähtajaline	fixed-term	срочный (временный)
659	14	elukoht	place of residence	место жительства
660	14	registreerima	to register	регистрировать
661	14	avaldus	application	заявление
662	14	taotlus	application, request	ходатайство
663	14	taotlema	to apply for	ходатайствовать
664	14	esitama	to submit	подавать (заявление)
665	14	riigilõiv	state fee	госпошлина
666	14	ametnik	civil servant	чиновник
667	14	ametiasutus	government agency	государственное учреждение
668	14	keelduma	to refuse	отказываться
669	14	vastuvõtt	reception (hours)	приём
670	14	maks	tax	налог
671	14	tulumaks	income tax	подоходный налог
672	14	maksuamet	tax office	налоговый департамент
673	14	tuludeklaratsioon	income tax return	декларация о доходах
674	14	deklareerima	to declare	декларировать
675	14	toetus	benefit, allowance	пособие
676	14	trahv	fine	штраф
677	14	kuritegu	crime	преступление
678	14	rikkuma	to violate	нарушать
679	14	kohus	court	суд
680	14	karistus	punishment	наказание
681	14	teatama	to notify, to report	сообщать
682	14	kaebus	complaint	жалоба
683	14	valimised	elections	выборы
684	14	hääletama	to vote	голосовать
685	14	kandidaat	candidate	кандидат
686	14	erakond	political party	партия
687	14	valitsus	government	правительство
688	14	omavalitsus	local government	самоуправление
689	14	seadus	law	закон
690	14	õigus	right	право
691	14	kohustus	obligation	обязанность
692	14	kohustuslik	mandatory	обязательный
693	14	järgima	to comply with	соблюдать
694	14	ametlik	official	официальный
695	14	seaduslik	legal	законный
696	15	oluline	important	важный
697	15	erinev	different	разный, отличающийся
698	15	sarnane	similar	похожий
699	15	tavaline	usual, ordinary	обычный
700	15	võimalik	possible	возможный
701	15	vajalik	necessary	необходимый
702	15	kasulik	useful	полезный
703	15	keeruline	complicated	сложный
704	15	kindel	sure, certain	уверенный, определённый
705	15	sobiv	suitable	подходящий
706	15	peamine	main	главный
707	15	tavaliselt	usually	обычно
708	15	kahjuks	unfortunately	к сожалению
709	15	õnneks	fortunately	к счастью
710	15	kindlasti	certainly	обязательно, наверняка
711	15	tõenäoliselt	probably	вероятно
712	15	eriti	especially	особенно
713	15	peaaegu	almost	почти
714	15	tegelikult	actually	на самом деле
715	15	kuigi	although	хотя
716	15	kuna	because, since	поскольку, так как
717	15	kuid	but, however	но, однако
718	15	seega	thus, so	следовательно, итак
719	15	seetõttu	therefore	поэтому
720	15	siiski	nevertheless	всё-таки, всё же
721	15	vaid	but (after negation)	а (после отрицания)
722	15	ega	nor, and not	и не, ни
723	15	selleks et	in order to	для того чтобы
724	15	niipea kui	as soon as	как только
725	15	muidu	otherwise	иначе, а то
726	15	lisaks	in addition	кроме того
727	15	samuti	also, likewise	также
728	15	hulk	amount, quantity	количество
729	15	enamik	most, majority	большинство
730	15	umbes	approximately	примерно
731	15	vähemalt	at least	по крайней мере
732	15	piisavalt	enough	достаточно
733	15	üsna	quite, rather	довольно
734	15	täiesti	completely	совершенно
735	15	ülejäänud	the rest, remaining	остальной
736	15	esiteks	firstly	во-первых
737	15	kokkuvõtteks	in conclusion	в заключение
738	15	minu arvates	in my opinion	по-моему
739	15	ausalt öeldes	to be honest	честно говоря
740	15	muide	by the way	кстати
741	15	igatahes	anyway, in any case	во всяком случае
742	15	teisisõnu	in other words	другими словами
743	15	lõpuks	finally	наконец
744	15	tunduma	to seem	казаться
745	15	tähendama	to mean	означать
\.


--
-- Data for Name: colors; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.colors (id, word, translation, ru, swatch) FROM stdin;
1	punane	red	красный	#e53935
2	sinine	blue	синий	#1e88e5
3	kollane	yellow	жёлтый	#fdd835
4	roheline	green	зелёный	#43a047
5	must	black	чёрный	#000000
6	valge	white	белый	#ffffff
7	hall	grey	серый	#9e9e9e
8	pruun	brown	коричневый	#795548
9	oranž	orange	оранжевый	#fb8c00
10	roosa	pink	розовый	#f48fb1
11	lilla	purple	фиолетовый	#8e24aa
12	helesinine	light blue	голубой	#81d4fa
\.


--
-- Data for Name: exercises; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.exercises (id, word, translation, ru, difficulty) FROM stdin;
1	Tere	Hello	Привет	Beginner
2	Aitäh	Thank you	Спасибо	Beginner
3	Palun	Please	Пожалуйста	Beginner
4	ma läksin	I went (minema)	я пошёл (minema)	Elementary
5	ma sõin	I ate (sööma)	я ел (sööma)	Elementary
6	ma ostsin	I bought (ostma)	я купил (ostma)	Elementary
7	ma nägin	I saw (nägema)	я видел (nägema)	Elementary
8	sa rääkisid	you spoke (rääkima)	ты говорил (rääkima)	Elementary
9	ta luges	he/she read (lugema)	он/она читал(а) (lugema)	Elementary
10	ta tuli	he/she came (tulema)	он/она пришёл (-ла) (tulema)	Elementary
11	ta oli	he/she was (olema)	он/она был(а) (olema)	Elementary
12	me tegime	we did (tegema)	мы делали (tegema)	Elementary
13	me jõime	we drank (jooma)	мы пили (jooma)	Elementary
14	me olime	we were (olema)	мы были (olema)	Elementary
15	nad elasid	they lived (elama)	они жили (elama)	Elementary
16	minu	my	мой	Beginner
17	nimi	name	имя	Beginner
18	ja	and	и	Beginner
19	ma	I	я	Beginner
20	elan	I live (elama)	я живу (elama)	Beginner
21	räägin	I talk (rääkima)	я говорю (rääkima)	Beginner
22	teile	to you (polite or plural)	вам	Beginner
23	oma	own	свой	Beginner
24	perest	about family (pere)	о семье (pere)	Beginner
25	mul on	I have	у меня есть	Beginner
26	on	is	есть (является)	Beginner
27	ema	mother	мама	Beginner
28	isa	father	папа	Beginner
29	üks	one	один	Beginner
30	õde	sister	сестра	Beginner
31	töötab	works (töötama)	работает (töötama)	Beginner
32	gümnaasiumis	at the gymnasium (high school)	в гимназии	Beginner
33	inglise	English	английский	Beginner
34	keele	language (keel, genitive)	языка (keel, род. п.)	Beginner
35	õpetaja	teacher	учитель	Beginner
36	tema	his / her	его / её	Beginner
37	lossis	in the castle (loss)	в замке (loss)	Beginner
38	seal	there	там	Beginner
39	asub	is located (asuma)	находится (asuma)	Beginner
40	muuseum	museum	музей	Beginner
41	mu	my (informal)	мой (разг.)	Beginner
42	töötanud	worked (töötama)	работал (töötama)	Beginner
43	juba	already	уже	Beginner
44	aastat	years (aasta)	лет (aasta)	Beginner
45	nii et	so	так что	Beginner
46	ta	he / she	он / она	Beginner
47	ise	himself / herself	сам / сама	Beginner
48	ka	also	тоже	Beginner
49	nagu	like	как	Beginner
50	muuseumieksponaat	museum exhibit	музейный экспонат	Beginner
51	õe	sister's (õde)	сестры (õde, род. п.)	Beginner
52	õppinud	studied (õppima)	учился (õppima)	Beginner
53	psühholoogiat	psychology	психологию	Beginner
54	aga	but	но	Beginner
55	praegu	now	сейчас	Beginner
56	joogaõpetaja	yoga teacher	учитель йоги	Beginner
57	olen	I am (olema)	я есть (olema)	Beginner
58	abielus	married	женат / замужем	Beginner
59	kes	who	кто	Beginner
60	on pärit	is from	родом из	Beginner
61	meil on	we have	у нас есть	Beginner
62	väike	small	маленький	Beginner
63	armas	dear / lovely	милый	Beginner
64	tütar	daughter	дочь	Beginner
65	ei ole	is not	не является / нет	Beginner
66	autot	car (auto)	машину (auto)	Beginner
67	muidugi	of course	конечно	Beginner
68	jalgrattad	bicycles (jalgratas)	велосипеды (jalgratas)	Beginner
69	nojah	well, yes	ну да	Beginner
70	eks	surely; isn't it? (particle)	ведь; не так ли? (частица)	Beginner
71	ole	be (form used in ei ole and eks ta ole)	быть, есть (форма в ei ole и eks ta ole)	Beginner
72	kuule	listen!; hear (after ei)	слушай!; слышать (после ei)	Beginner
73	tunnen	I know; I recognise	я знаю; я узнаю	Beginner
74	sind	you (object)	тебя	Beginner
75	sa	you (singular, short form)	ты (краткая форма)	Beginner
76	töötad	you work	ты работаешь	Beginner
77	selles	in this; in that	в этом; в том	Beginner
78	kõrges	in a tall, high (building)	в высоком (доме)	Beginner
79	hallis	in a grey (building)	в сером (доме)	Beginner
80	majas	in a house; in a building	в доме; в здании	Beginner
81	mina	I (full, emphatic form)	я (полная, ударная форма)	Beginner
82	küll	indeed; certainly (emphasis)	уж; действительно (усилительная частица)	Beginner
83	ei	not (verb negator)	не (отрицание глагола)	Beginner
84	tunne	know (a person); feel (after ei, from tundma)	знать (кого-то); чувствовать (после ei, от tundma)	Beginner
85	tööta	work (after ei)	работать (после ei)	Beginner
86	puhkusel	on holiday; on leave	в отпуске	Beginner
87	saame	we get; we become	мы получаем; мы становимся	Beginner
88	siis	then; in that case	тогда; в таком случае	Beginner
89	tuttavaks	acquainted (in saame tuttavaks)	знакомыми (в saame tuttavaks)	Beginner
90	Mart	Mart (male given name)	Март (мужское имя)	Beginner
91	oo	oh!	о!	Beginner
92	keda	whom; who (object)	кого	Beginner
93	näen	I see	я вижу	Beginner
94	kas	whether; yes/no question particle	ли; вопросительная частица	Beginner
95	see	this; that	это; этот; тот	Beginner
96	oled	you are	ты есть; ты являешься	Beginner
97	sina	you (singular, full form)	ты (полная форма)	Beginner
98	tea	know (after ei)	знать (после ei)	Beginner
99	me	we	мы	Beginner
100	oleme	we are	мы есть; мы являемся	Beginner
101	tuttavad	acquainted; familiar (plural)	знакомые; знакомы	Beginner
102	oi	oh!; oops!	ой!	Beginner
103	vabandust	sorry; excuse me	извините; прошу прощения	Beginner
104	nüüd	now	теперь; сейчас	Beginner
105	et	that (conjunction)	что (союз)	Beginner
106	pole	am/is/are not (ei ole)	не является; нет (сокращённое ei ole)	Beginner
107	tõesti	really; indeed	действительно; правда	Beginner
108	tule	come!	приходи!	Beginner
109	mulle	to me	мне	Beginner
110	külla	for a visit	в гости	Beginner
111	mis	what	что	Beginner
112	räägid	you speak; you are saying	ты говоришь	Beginner
113	ikka	still; nevertheless	всё ещё; по-прежнему; всё равно	Beginner
114	sul	you (in sul on: you have)	у тебя (краткая форма sinul)	Beginner
115	vana	old	старый	Beginner
116	telefon	telephone; phone	телефон	Beginner
117	mul	I (in mul on: I have)	у меня (краткая форма minul)	Beginner
118	tutt-uus	brand-new (source spelling; standard: tuttuus)	совершенно новый (в тексте с дефисом; нормативно: tuttuus)	Beginner
119	sinu	your; yours	твой; твоего	Beginner
120	kõrvad	ears	уши	Beginner
121	vist	probably; apparently	наверное; видимо	Beginner
122	vanad	old (plural)	старые	Beginner
123	pakun	I offer	я предлагаю	Beginner
124	sulle	to you (singular)	тебе	Beginner
125	natuke	a little; a bit	немного; чуть-чуть	Beginner
126	kooki	some cake (partitive of kook)	торта; пирога (часть; форма kook)	Beginner
127	kui	how (in kui palju); when; if	как (в kui palju); когда; если	Beginner
128	palju	much; many; a lot	много	Beginner
129	noh	well (interjection)	ну (междометие)	Beginner
130	mitte	not (before non-verbs: mitte kunagi, mitte mina)	не (не при глаголе: mitte kunagi, mitte mina)	Beginner
131	liiga	too; excessively	слишком	Beginner
132	vähe	little; few; not much	мало	Beginner
133	ära	do not (prohibitive particle)	не (запрет)	Beginner
134	parem	better	лучше	Beginner
135	paku	offer!; in ära paku: do not offer	предлагай!; в ära paku: не предлагай	Beginner
136	suur	big; large; great	большой	Beginner
137	koogisõber	cake lover; fan of cake	любитель торта; любитель пирогов	Beginner
138	pakkuma	to offer (MA form)	предлагать (форма MA)	Beginner
139	pakkuda	to offer (DA form)	предлагать (форма DA)	Beginner
140	tahad	you want	ты хочешь	Beginner
141	eks ta ole	that's how it is; indeed	так оно и есть; ну да	Elementary
142	saame tuttavaks	let's get acquainted	давай(те) познакомимся	Elementary
143	ei tunne	do not know; do not recognise	не знаю; не узнаю	Elementary
144	ei tööta	do not work	не работаю	Elementary
145	olen puhkusel	I am on holiday; I am on leave	я в отпуске	Elementary
146	ei tea	do not know	не знаю	Elementary
147	tule külla	come and visit	приходи в гости	Elementary
148	tule mulle külla	come and visit me	приходи ко мне в гости	Elementary
149	ei kuule	cannot hear	не слышу	Elementary
150	kui palju	how much; how many	сколько	Elementary
151	liiga palju	too much; too many	слишком много	Elementary
152	liiga vähe	too little; too few	слишком мало	Elementary
153	ära paku	do not offer	не предлагай	Elementary
154	ära parem paku	you'd better not offer	лучше не предлагай	Elementary
155	äia	father-in-law's (äi)	тестя / свёкра (äi, род. п.)	Beginner
156	oa	bean (uba, genitive)	боба / фасоли (uba, род. п.)	Beginner
157	aia	garden's (aed)	сада (aed, род. п.)	Beginner
158	õie	flower's (õis)	цветка (õis, род. п.)	Beginner
159	au	honour	честь	Beginner
\.


--
-- Data for Name: gradation; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.gradation (id, grp, sg, pl, translation, ru, picture) FROM stdin;
1	T → D, K → G, P → B	TOR[T]	TOR[D]ID	cake	торт	🎂
2	T → D, K → G, P → B	KUR[K]	KUR[G]ID	cucumber	огурец	🥒
3	T → D, K → G, P → B	VAI[P]	VAI[B]AD	carpet	ковёр	\N
4	PP → P, TT → T, KK → K	KA[PP]	KA[P]ID	cupboard	шкаф	🗄️
5	PP → P, TT → T, KK → K	PO[TT]	PO[T]ID	pot	горшок	🪴
6	PP → P, TT → T, KK → K	TE[KK]	TE[K]ID	blanket	одеяло	🛏️
7	PP → P, TT → T, KK → K	KU[KK]	KU[K]ED	rooster	петух	🐓
8	D, B or G drops, the vowel changes · Выпадает D, B или G, меняется гласный	[PIDU]	[PEOD]	party	праздник	🎉
9	D, B or G drops, the vowel changes · Выпадает D, B или G, меняется гласный	[TUBA]	[TOAD]	room	комната	🚪
10	D, B or G drops, the vowel changes · Выпадает D, B или G, меняется гласный	[NUGA]	[NOAD]	knife	нож	🔪
\.


--
-- Data for Name: verbs; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.verbs (id, ma, da, n, translation, ru, highlight, picture, ma_color, da_color, n_color) FROM stdin;
1	olema	olla	olen	to be	быть		\N	\N	\N	\N
2	elama	elada	elan	to live	жить	forms	🏠	\N	\N	cyan
3	rääkima	rääkida	räägin	to speak	говорить		🗣️	green	green	yellow
4	ütlema	öelda	ütlen	to say	сказать		💬	green	yellow	green
5	sööma	süüa	söön	to eat	есть		🍽️	green	yellow	green
6	jooma	juua	joon	to drink	пить		🥤	green	yellow	green
7	kirjutama	kirjutada	kirjutan	to write	писать	forms	✍️	\N	\N	cyan
8	lugema	lugeda	loen	to read	читать		📖	green	green	yellow
9	töötama	töötada	töötan	to work	работать	forms	💼	\N	\N	cyan
10	mängima	mängida	mängin	to play	играть	forms	🎲	\N	\N	cyan
11	puhkama	puhata	puhkan	to rest	отдыхать		🛋️	green	yellow	green
12	minema	minna	lähen	to go	идти		🚶	magenta	magenta	magenta
13	tulema	tulla	tulen	to come	приходить		🚪	\N	\N	\N
14	käima	käia	käin	to go (regularly), to visit	ходить		👣	\N	\N	\N
15	ostma	osta	ostan	to buy	покупать		🛒	\N	\N	\N
16	müüma	müüa	müün	to sell	продавать		💰	\N	\N	\N
17	jooksma	joosta	jooksen	to run	бегать		🏃	\N	\N	\N
18	nägema	näha	näen	to see	видеть		👁️	\N	\N	\N
19	vaatama	vaadata	vaatan	to watch, to look	смотреть	forms	👀	green	yellow	green
20	mõtlema	mõelda	mõtlen	to think	думать	forms	🤔	green	yellow	green
21	istuma	istuda	istun	to sit	сидеть	n	🪑	\N	\N	cyan
22	sõitma	sõita	sõidan	to drive, to ride	ехать		🚗	\N	\N	\N
23	jalutama	jalutada	jalutan	to walk, to stroll	гулять	n	🌳	\N	\N	cyan
24	magama	magada	magan	to sleep	спать	n	😴	\N	\N	cyan
25	tantsima	tantsida	tantsin	to dance	танцевать	n	💃	\N	\N	cyan
26	laulma	laulda	laulan	to sing	петь		🎤	\N	\N	\N
27	aitama	aidata	aitan	to help	помогать	forms	🤝	green	yellow	green
28	otsima	otsida	otsin	to look for, to search	искать	n	🔍	\N	\N	cyan
29	armastama	armastada	armastan	to love	любить	n	❤️	\N	\N	cyan
30	koristama	koristada	koristan	to clean, to tidy up	убирать	n	🧹	\N	\N	cyan
31	küsima	küsida	küsin	to ask (a question)	спрашивать	n	❓	\N	\N	cyan
32	vastama	vastata	vastan	to answer	отвечать		🗨️	\N	\N	\N
33	õpetama	õpetada	õpetan	to teach	учить (преподавать)	n	👩‍🏫	\N	\N	cyan
34	õppima	õppida	õpin	to learn, to study	учиться, изучать	forms	📚	green	green	yellow
35	ootama	oodata	ootan	to wait	ждать	forms	⏳	green	yellow	green
36	kuulma	kuulda	kuulen	to hear	слышать		👂	\N	\N	\N
37	kuulama	kuulata	kuulan	to listen	слушать		🎧	\N	\N	\N
38	unustama	unustada	unustan	to forget	забывать	n	🤷	\N	\N	cyan
39	unistama	unistada	unistan	to dream (of), to daydream	мечтать	n	💭	\N	\N	cyan
40	ujuma	ujuda	ujun	to swim	плавать	n	🏊	\N	\N	cyan
41	pildistama	pildistada	pildistan	to take pictures	фотографировать	n	📷	\N	\N	cyan
42	kohtuma	kohtuda	kohtun	to meet	встречаться	n	👥	\N	\N	cyan
43	jääma	jääda	jään	to stay, to remain	оставаться		🧍	\N	\N	\N
44	jätma	jätta	jätan	to leave (something)	оставлять		\N	\N	\N	\N
45	viima	viia	viin	to take (somewhere), to carry	относить, отвозить		🚚	\N	\N	\N
46	tooma	tuua	toon	to bring	приносить		📥	\N	\N	\N
47	oskama	osata	oskan	to know how, to be skilled at	уметь	forms	🎓	green	yellow	green
48	tahtma	tahta	tahan	to want	хотеть		🙋	\N	\N	\N
49	kinkima	kinkida	kingin	to give as a present	дарить	forms	🎁	green	green	yellow
50	tundma	tunda	tunnen	to feel; to know (a person)	чувствовать; знать (кого-то)		💓	\N	\N	\N
51	ärkama	ärgata	ärkan	to wake up	просыпаться	forms	⏰	green	green	yellow
52	pakkuma	pakkuda	pakun	to offer	предлагать	forms	🍰	green	green	green
53	võtama	võtta	võtan	to take	брать		\N	\N	\N	\N
54	panema	panna	panen	to put	класть		\N	\N	\N	\N
55	andma	anda	annan	to give	давать		\N	\N	\N	\N
56	saama	saada	saan	to get, to receive	получать	n	\N	\N	\N	cyan
57	saatma	saata	saadan	to send	отправлять		\N	\N	\N	\N
58	naerma	naerda	naeran	to laugh	смеяться		\N	\N	\N	\N
59	nutma	nutta	nutan	to cry	плакать		\N	\N	\N	\N
60	maksma	maksta	maksan	to pay	платить		\N	\N	\N	\N
61	pesema	pesta	pesen	to wash	мыть		\N	\N	\N	\N
62	reisima	reisida	reisin	to travel	путешествовать	n	\N	\N	\N	cyan
63	tõlkima	tõlkida	tõlgin	to translate	переводить	forms	\N	green	green	yellow
64	hilinema	hilineda	hilinen	to be late	опаздывать	n	\N	\N	\N	cyan
65	helistama	helistada	helistan	to call (by phone)	звонить	n	\N	\N	\N	cyan
66	tegema	teha	teen	to do, to make	делать		\N	\N	\N	\N
67	teadma	teada	tean	to know (a fact)	знать		\N	\N	\N	\N
\.


--
-- Data for Name: word_progress; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.word_progress (word, correct_count, wrong_count, streak, last_correct_at, last_answered_at) FROM stdin;
müüma	0	1	0	\N	2026-10-29 15:37:23.668751+01
müüa	0	1	0	\N	2026-10-29 15:37:23.708387+01
müün	0	1	0	\N	2026-10-29 15:37:23.748111+01
töötama	0	1	0	\N	2026-10-29 15:57:46.291312+01
töötada	0	1	0	\N	2026-10-29 15:57:46.313174+01
töötan	0	1	0	\N	2026-10-29 15:57:46.366044+01
ujuma	1	0	1	2026-10-29 16:00:38.901877+01	2026-10-29 16:00:38.901877+01
ujuda	1	0	1	2026-10-29 16:00:38.947525+01	2026-10-29 16:00:38.947525+01
ujun	1	0	1	2026-10-29 16:00:38.997629+01	2026-10-29 16:00:38.997629+01
tort	1	0	1	2026-10-29 16:02:07.478857+01	2026-10-29 16:02:07.478857+01
tordid	0	1	0	\N	2026-10-29 16:02:07.559171+01
valge	1	0	1	2026-10-29 16:06:18.623594+01	2026-10-29 16:06:18.623594+01
hall	0	1	0	\N	2026-10-29 16:07:57.12157+01
tõlkisin	0	1	0	\N	2026-10-29 16:09:07.896139+01
tõlkis	0	1	0	\N	2026-10-29 16:09:07.942119+01
kapp	1	0	1	2026-10-29 16:09:44.802537+01	2026-10-29 16:09:44.802537+01
kapid	1	0	1	2026-10-29 16:09:44.846493+01	2026-10-29 16:09:44.846493+01
kukk	0	1	0	\N	2026-10-29 16:10:05.881008+01
kuked	0	1	0	\N	2026-10-29 16:10:05.925775+01
nuga	1	0	1	2026-10-29 16:10:19.617876+01	2026-10-29 16:10:19.617876+01
noad	1	0	1	2026-10-29 16:10:19.669994+01	2026-10-29 16:10:19.669994+01
ootama	1	0	1	2026-10-29 16:41:40.294283+01	2026-10-29 16:41:40.294283+01
oodata	0	1	0	\N	2026-10-29 16:41:40.339677+01
ootan	1	0	1	2026-10-29 16:41:40.384165+01	2026-10-29 16:41:40.384165+01
käima	0	1	0	\N	2026-10-29 16:42:07.53952+01
käia	0	1	0	\N	2026-10-29 16:42:07.606035+01
käin	0	1	0	\N	2026-10-29 16:42:07.653342+01
õppima	0	1	0	\N	2026-10-29 16:42:27.843949+01
õppida	0	1	0	\N	2026-10-29 16:42:27.888656+01
õpin	1	0	1	2026-10-29 16:42:27.928917+01	2026-10-29 16:42:27.928917+01
kümme	0	1	0	\N	2026-10-29 17:13:06.451529+01
üheksakümmend	0	1	0	\N	2026-10-29 17:13:25.38223+01
seitseteist	1	0	1	2026-10-29 17:19:17.885438+01	2026-10-29 17:19:17.885438+01
ära parem paku	0	1	0	\N	2026-10-30 08:09:13.707005+01
helesinine	0	1	0	\N	2026-10-30 08:19:44.609206+01
sinine	1	1	1	2026-10-30 08:19:50.748302+01	2026-10-30 08:19:50.748302+01
roosa	1	1	0	2026-10-29 16:06:07.342634+01	2026-10-30 08:20:23.675553+01
kollane	0	1	0	\N	2026-10-30 08:20:37.713761+01
punane	1	0	1	2026-10-30 08:20:46.300638+01	2026-10-30 08:20:46.300638+01
roheline	1	0	1	2026-10-30 08:20:58.093197+01	2026-10-30 08:20:58.093197+01
oranž	0	2	0	\N	2026-10-30 08:21:08.591818+01
lugema	1	0	1	2026-11-03 18:36:46.326718+01	2026-11-03 18:36:46.326718+01
lugeda	1	0	1	2026-11-03 18:36:46.3737+01	2026-11-03 18:36:46.3737+01
loen	1	0	1	2026-11-03 18:36:46.419998+01	2026-11-03 18:36:46.419998+01
rääkima	0	1	0	\N	2026-11-03 18:37:09.509807+01
rääkida	0	1	0	\N	2026-11-03 18:37:09.556958+01
räägin	1	0	1	2026-11-03 18:37:09.601006+01	2026-11-03 18:37:09.601006+01
kurk	2	0	2	2026-11-03 18:38:14.325891+01	2026-11-03 18:38:14.325891+01
kurgid	2	0	2	2026-11-03 18:38:14.377377+01	2026-11-03 18:38:14.377377+01
tekk	1	0	1	2026-11-03 18:40:34.235335+01	2026-11-03 18:40:34.235335+01
tekid	1	0	1	2026-11-03 18:40:34.31578+01	2026-11-03 18:40:34.31578+01
pidu	1	0	1	2026-11-03 18:40:44.312063+01	2026-11-03 18:40:44.312063+01
peod	1	0	1	2026-11-03 18:40:44.359875+01	2026-11-03 18:40:44.359875+01
\.


--
-- Name: answers_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.answers_id_seq', 55, true);


--
-- Name: b1_words_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.b1_words_id_seq', 745, true);


--
-- PostgreSQL database dump complete
--

\unrestrict Rpp0orSG6k4Hc6AE6AP1EOFPTdnkqU0MVYYDh8T91uolRL1O8fFy9dI5VPBBO64

