# cup

dead-simple stupid file encryption

# usage

example usage with a compressed archive

encryption

```bash
tar -cf - /path/to/dir | zstd -q | nix run github:sotormd/cup -- e > /path/to/cup
```

decryption

```bash
< /path/to/cup nix run github:sotormd/cup -- d | zstd -d | tar -xf -
```
