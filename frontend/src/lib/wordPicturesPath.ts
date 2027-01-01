// Путь к общим иллюстрациям. Вынесен отдельно: `import.meta.env` есть только в Vite,
// а wordIllustrations.ts импортируют и генераторы под обычным Node/tsx.
export const wordPicturesPath = `${import.meta.env.BASE_URL}word-pictures/`;
