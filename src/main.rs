use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, AeadCore, KeyInit, OsRng},
};
use getrandom::fill;
use rpassword::read_password;
use std::env;
use std::io::{self, Read, Write};
use zeroize::Zeroize;

fn read_password_input() -> Result<Vec<u8>, io::Error> {
    match io::Write::flush(&mut io::stdout()) {
        Ok(_) => {}
        Err(e) => return Err(e),
    };
    match read_password() {
        Ok(v) => return Ok(v.into_bytes()),
        Err(e) => return Err(e),
    }
}

fn read_password_once() -> Result<Vec<u8>, io::Error> {
    eprint!("Enter Password   : ");
    match read_password_input() {
        Ok(v) => return Ok(v),
        Err(e) => return Err(e),
    };
}

fn read_password_twice() -> Result<Vec<u8>, io::Error> {
    eprint!("Enter Password   : ");
    let pw1 = match read_password_input() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };

    eprint!("Confirm Password : ");
    let pw2 = match read_password_input() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };

    if pw1 != pw2 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "passwords do not match",
        ));
    }

    return Ok(pw1);
}

fn generate_salt() -> Result<[u8; 32], getrandom::Error> {
    let mut salt = [0u8; 32];

    match fill(&mut salt) {
        Ok(_) => return Ok(salt),
        Err(e) => return Err(e),
    }
}

fn derive_key(password: &[u8], salt: &[u8]) -> Result<[u8; 32], argon2::Error> {
    let params = match Params::new(
        512 * 1024, // memory cost, 512 MiB
        4,          // iterations (time cost)
        4,          // parallelism
        Some(32),   // output length of 32 bytes
    ) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };

    let kdf = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut key = [0u8; 32];
    match kdf.hash_password_into(password, salt, &mut key) {
        Ok(_) => return Ok(key),
        Err(e) => return Err(e),
    }
}

fn encrypt(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, chacha20poly1305::Error> {
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let cipher = XChaCha20Poly1305::new(key.into());
    let ciphertext = match cipher.encrypt(&nonce, plaintext) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };

    let mut out = Vec::with_capacity(24 + ciphertext.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);

    return Ok(out);
}

fn decrypt(key: &[u8; 32], ciphertext: &[u8]) -> Result<Vec<u8>, chacha20poly1305::Error> {
    let (nonce_bytes, ciphertext) = ciphertext.split_at(24);
    let nonce = XNonce::from_slice(nonce_bytes);
    let cipher = XChaCha20Poly1305::new(key.into());

    match cipher.decrypt(&nonce, ciphertext) {
        Ok(v) => return Ok(v),
        Err(e) => return Err(e),
    }
}

fn main() {
    let verb = match env::args().nth(1).as_deref() {
        Some("encrypt") => "encrypt",
        Some("decrypt") => "decrypt",
        _ => {
            eprintln!("Usage: cup <encrypt|decrypt>");
            return;
        }
    };

    let mut input = Vec::new();
    match io::stdin().read_to_end(&mut input) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Error: (while reading from stdin) {}", e);
            return;
        }
    };

    let mut output = Vec::new();
    if verb == "encrypt" {
        let mut pw = match read_password_twice() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: (while reading password) {}", e);
                return;
            }
        };

        let salt = match generate_salt() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: (while generating salt) {}", e);
                return;
            }
        };

        let mut key = match derive_key(&pw, &salt) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: (while deriving key) {}", e);
                return;
            }
        };

        pw.zeroize();

        let cipher_output = match encrypt(&key, &input) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: (while encrypting) {}", e);
                return;
            }
        };

        key.zeroize();

        output = Vec::with_capacity(32 + cipher_output.len());
        output.extend_from_slice(&salt);
        output.extend_from_slice(&cipher_output);
    } else if verb == "decrypt" {
        if input.len() < 32 + 24 {
            eprintln!("Error: (while decrypting) plaintext size too small");
            return;
        }

        let (salt, cipher_input) = input.split_at(32);

        let mut pw = match read_password_once() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: (while reading password) {}", e);
                return;
            }
        };

        let mut key = match derive_key(&pw, &salt) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: (while deriving key) {}", e);
                return;
            }
        };

        pw.zeroize();

        output = match decrypt(&key, &cipher_input) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: (while decrypting) {}", e);
                return;
            }
        };

        key.zeroize();
    }

    let mut stdout = io::stdout().lock();
    match stdout.write_all(&output) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Error: (while writing to stdout) {}", e);
            return;
        }
    }

    input.zeroize();
    output.zeroize();
}
