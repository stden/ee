--
-- PostgreSQL database dump
--

\restrict xGjXIJAJjObmzFVOAe1BNClkRUCjMkKiQAmlLF82meQUxfDSoATotdsHBEWIhel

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

SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: answers; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.answers (
    id bigint NOT NULL,
    word text NOT NULL,
    answer text NOT NULL,
    correct boolean NOT NULL,
    answered_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: answers_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.answers_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: answers_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.answers_id_seq OWNED BY public.answers.id;


--
-- Name: b1_themes; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.b1_themes (
    id integer NOT NULL,
    theme text NOT NULL,
    ru text NOT NULL,
    translation text NOT NULL
);


--
-- Name: b1_words; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.b1_words (
    id integer NOT NULL,
    theme_id integer NOT NULL,
    word text NOT NULL,
    translation text NOT NULL,
    ru text NOT NULL
);


--
-- Name: b1_words_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.b1_words_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: b1_words_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.b1_words_id_seq OWNED BY public.b1_words.id;


--
-- Name: colors; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.colors (
    id integer NOT NULL,
    word text NOT NULL,
    translation text NOT NULL,
    ru text NOT NULL,
    swatch text NOT NULL
);


--
-- Name: exercises; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.exercises (
    id integer NOT NULL,
    word text NOT NULL,
    translation text NOT NULL,
    ru text NOT NULL,
    difficulty text NOT NULL
);


--
-- Name: gradation; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.gradation (
    id integer NOT NULL,
    grp text NOT NULL,
    sg text NOT NULL,
    pl text NOT NULL,
    translation text NOT NULL,
    ru text NOT NULL,
    picture text
);


--
-- Name: verbs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.verbs (
    id integer NOT NULL,
    ma text NOT NULL,
    da text NOT NULL,
    n text NOT NULL,
    translation text NOT NULL,
    ru text NOT NULL,
    highlight text NOT NULL,
    picture text,
    ma_color text,
    da_color text,
    n_color text
);


--
-- Name: word_progress; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.word_progress (
    word text NOT NULL,
    correct_count integer DEFAULT 0 NOT NULL,
    wrong_count integer DEFAULT 0 NOT NULL,
    streak integer DEFAULT 0 NOT NULL,
    last_correct_at timestamp with time zone,
    last_answered_at timestamp with time zone NOT NULL
);


--
-- Name: answers id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.answers ALTER COLUMN id SET DEFAULT nextval('public.answers_id_seq'::regclass);


--
-- Name: b1_words id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.b1_words ALTER COLUMN id SET DEFAULT nextval('public.b1_words_id_seq'::regclass);


--
-- Name: answers answers_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.answers
    ADD CONSTRAINT answers_pkey PRIMARY KEY (id);


--
-- Name: b1_themes b1_themes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.b1_themes
    ADD CONSTRAINT b1_themes_pkey PRIMARY KEY (id);


--
-- Name: b1_words b1_words_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.b1_words
    ADD CONSTRAINT b1_words_pkey PRIMARY KEY (id);


--
-- Name: colors colors_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.colors
    ADD CONSTRAINT colors_pkey PRIMARY KEY (id);


--
-- Name: exercises exercises_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.exercises
    ADD CONSTRAINT exercises_pkey PRIMARY KEY (id);


--
-- Name: gradation gradation_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.gradation
    ADD CONSTRAINT gradation_pkey PRIMARY KEY (id);


--
-- Name: verbs verbs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.verbs
    ADD CONSTRAINT verbs_pkey PRIMARY KEY (id);


--
-- Name: word_progress word_progress_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.word_progress
    ADD CONSTRAINT word_progress_pkey PRIMARY KEY (word);


--
-- Name: answers_word_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX answers_word_idx ON public.answers USING btree (word, answered_at DESC);


--
-- Name: b1_words b1_words_theme_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.b1_words
    ADD CONSTRAINT b1_words_theme_id_fkey FOREIGN KEY (theme_id) REFERENCES public.b1_themes(id);


--
-- PostgreSQL database dump complete
--

\unrestrict xGjXIJAJjObmzFVOAe1BNClkRUCjMkKiQAmlLF82meQUxfDSoATotdsHBEWIhel

