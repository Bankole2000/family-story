# Test fixtures

- `google-test-key-a.pk8`, `google-test-key-b.pk8`: throwaway 2048-bit RSA keys (PKCS#8, DER)
  that `tests/google.rs` uses to sign fake Google ID tokens and to serve them as a local JWKS.
  They protect nothing and are never used outside the tests. Made with
  `openssl genrsa 2048`, then `openssl pkcs8 -topk8 -nocrypt -outform der` (the form ring reads).
