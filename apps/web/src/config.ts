// Public configuration, built into the site. Never put secrets here.
export const DEFAULT_API_URL = 'http://127.0.0.1:18084';

export const apiUrl: string = import.meta.env.VITE_API_URL || DEFAULT_API_URL;
