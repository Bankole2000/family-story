// Public configuration, built into the app. Never put secrets here.

/** The local api, as the desktop app and the iOS simulator reach it. */
export const DEFAULT_API_URL = 'http://127.0.0.1:18084';
/** The local api from the Android emulator: 10.0.2.2 is the host machine's loopback. */
export const ANDROID_EMULATOR_API_URL = 'http://10.0.2.2:18084';

/**
 * The api's base URL: `VITE_API_URL` when it is set, otherwise the local api as this
 * platform reaches it. A physical device needs `VITE_API_URL` set to an address it can reach.
 */
export function resolveApiUrl(
  configured: string | undefined,
  userAgent: string = globalThis.navigator?.userAgent ?? '',
): string {
  if (configured) return configured;
  return /Android/i.test(userAgent) ? ANDROID_EMULATOR_API_URL : DEFAULT_API_URL;
}

export const apiUrl: string = resolveApiUrl(import.meta.env.VITE_API_URL);
