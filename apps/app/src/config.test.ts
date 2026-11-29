// @vitest-environment node
import { describe, expect, it } from 'vitest';
import { ANDROID_EMULATOR_API_URL, DEFAULT_API_URL, resolveApiUrl } from './config';

const ANDROID_UA =
  'Mozilla/5.0 (Linux; Android 14; sdk_gphone64_x86_64; wv) AppleWebKit/537.36 Chrome/131.0 Mobile Safari/537.36';
const WINDOWS_UA =
  'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36 Edg/131.0';

describe('resolveApiUrl', () => {
  it('uses VITE_API_URL when it is set, on every platform', () => {
    expect(resolveApiUrl('https://api.example.test', ANDROID_UA)).toBe('https://api.example.test');
    expect(resolveApiUrl('https://api.example.test', WINDOWS_UA)).toBe('https://api.example.test');
  });

  it('defaults to the host loopback through 10.0.2.2 on Android', () => {
    expect(resolveApiUrl(undefined, ANDROID_UA)).toBe(ANDROID_EMULATOR_API_URL);
    expect(resolveApiUrl('', ANDROID_UA)).toBe('http://10.0.2.2:18084');
  });

  it('defaults to 127.0.0.1 elsewhere', () => {
    expect(resolveApiUrl(undefined, WINDOWS_UA)).toBe(DEFAULT_API_URL);
    expect(resolveApiUrl(undefined, '')).toBe('http://127.0.0.1:18084');
  });
});
