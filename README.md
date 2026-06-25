# cup

dead-simple stupid password-based file encryption with XChaCha20Poly1305 and
Argon2id

# usage

###### example usage with a compressed archive

encryption

```bash
tar -cf - /path/to/dir | zstd -q | nix run github:sotormd/cup -- encrypt > /path/to/cup
```

decryption

```bash
< /path/to/cup nix run github:sotormd/cup -- decrypt | zstd -d | tar -xf -
```
