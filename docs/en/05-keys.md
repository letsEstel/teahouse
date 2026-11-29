# Chapter 5　Keys and fingerprints

Previous: [The seating chart](04-chart.md) · Next: [Who may touch which file](06-rules.md)

Teahouse has no accounts and no passwords. So how does the house know that this post is being pushed by Auntie Wang, and not by someone who found her invitation code?

## Two new files on Auntie Wang's phone

The first time Auntie Wang opened the app, it created two files on her phone:

| File | What it is | Who sees it |
|---|---|---|
| `device` | The private key: an ed25519 private key, a few hundred bytes | This phone only. Mode 0600: only the app can read it |
| `device.pub` | The public key: one line `ssh-ed25519 AAAA… teahouse-device`, 89 bytes | Anyone. Handed to the house when an invitation is redeemed, written into the seating chart |

This pair of keys has one property: whatever is signed with the private key, anyone holding the public key can verify that this private key signed it — and cannot work out the private key from the public one.

The same key does three jobs in Teahouse:

1. **Entering**: sshd sets a puzzle, her phone answers with the private key (chapter 3).
2. **Signing**: each of her commits is signed with the private key; the signature lives in the commit and travels with the history to everyone's device.
3. **Matching**: the seating chart holds her public key. "Auntie Wang" is only a display name; what stands for her is the key.

So someone who finds the invitation code can only race her to an empty seat with it; once Auntie Wang has taken her seat, the code is spent, and the finder cannot pose as her, for want of the `device` file on her phone.

## Only one kind of key

ssh supports several kinds of key: RSA, ECDSA, ed25519… Teahouse accepts only ed25519.

| | ed25519 |
|---|---|
| Public key | 32 bytes |
| Options | None. RSA needs a length, ECDSA a curve; ed25519 has nothing to choose wrongly |
| Signatures | The same content and key always give the same signature; no randomness at signing time |

With only one kind, every key in the chart looks alike, which keeps the check "two people share a key" (rule 5 of chapter 4) simple and reliable.

## Close reading

How a public key is accepted:

<!-- from core/src/key.rs -->
```rust
        let point = r.string().ok_or_else(|| KeyError("truncated key".into()))?;
        if point.len() != 32 {
            return Err(KeyError("ed25519 key must be 32 bytes".into()));
        }
        if !r.buf.is_empty() {
            return Err(KeyError("trailing bytes in key".into()));
        }
        Ok(PublicKey {
            blob_b64: base64_encode(&blob),
        })
```

**What it does**: it decodes the base64 and reads the ssh format piece by piece: the algorithm name must be `ssh-ed25519`, the key itself exactly 32 bytes, nothing may follow. Then it encodes the bytes **again** before storing them.

**Why it is written this way**: the last step looks redundant — it came in as base64, why not store it as it was? Because more than one base64 spelling decodes to the same bytes. Stored as received, one key spelled two ways could count as two people in the chart. Re-encoded, a key has exactly one spelling.

How a fingerprint is computed:

<!-- from core/src/key.rs -->
```rust
    pub fn fingerprint(&self) -> String {
        let blob = base64_decode(&self.blob_b64).expect("checked when parsed");
        let mut h = crate::sha256::Sha256::new();
        h.update(&blob);
        format!(
            "SHA256:{}",
            base64_encode(&h.finish()).trim_end_matches('=')
        )
    }
```

**What it does**: one SHA-256 over the key's bytes, written as `SHA256:` plus 43 characters. That is the key's **fingerprint**: one key, one fingerprint, short enough for people to compare.

**Why it is written this way**: the format is exactly that of OpenSSH's `ssh-keygen -lf`. A test in `core/` holds a key whose fingerprint, by this code, is `SHA256:lx++ohV9/CHGh8+UuFCkhf2AfD+Idhh+D2W/lmuw2N8`; running the real `ssh-keygen -lf` on the same key prints the same string. So when a device is removed under "My devices", its fingerprint can be compared with other tools instead of taking Teahouse's word for it.

The SHA-256 used here is 179 lines in `core/src/sha256.rs`, written by hand, no library. It does two more jobs: naming attachments (`blob: sha256:…`, chapter 10), and storing only the hash of an invitation code, never the code (chapter 9).

The `ed25519:…vAlA9/AoLdti` shown in the audit log and by `teahouse-relay members` is something else: just the key's last 12 characters, so people can tell entries apart. It is **not** for security comparisons, and the code comment says so.

How a key is made on the device (this part is in the engine, `client/`):

<!-- from client/src/identity.rs -->
```rust
        std::fs::create_dir_all(root)?;
        let key =
            PrivateKey::random(&mut ssh_key::rand_core::OsRng, Algorithm::Ed25519).map_err(io)?;
        let pem = key.to_openssh(LineEnding::LF).map_err(io)?;
        write_private(&path, pem.as_bytes())?;
```

**What it does**: uses the operating system's randomness to make an ed25519 private key, and writes it to `device` in OpenSSH's format.

**Why it is written this way**: in OpenSSH's own format, the key can be used by `ssh` and `git` directly when needed: plain git can be a Teahouse member too (appendix B).

## Exercise

On a computer with OpenSSH:

```sh
ssh-keygen -t ed25519 -N '' -f /tmp/me
ssh-keygen -lf /tmp/me.pub
```

The first makes a key pair, the second prints the public key's fingerprint.

**Result**: `/tmp/me.pub` is one line starting with `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5`. That prefix is the same in every ed25519 public key: it is just the encoded algorithm name `ssh-ed25519`; what follows belongs to this key alone. The fingerprint starts with `SHA256:` followed by 43 characters.

## Summary

**In a word**: key.

**In a sentence**: who you are is which private key you hold.

**In a paragraph**: accounts and passwords mean the server keeps a password database, the most stealable thing a server can own (premise). So each device makes its own ed25519 key, the private half never leaves it, the public half goes into the seating chart; the same key enters, signs and matches; `core/` accepts one kind of key only and stores it in one spelling only (design). So there is no password on the house to steal, and posing as someone means getting hold of their device; the price is that a lost device or an uninstalled app takes the key with it, hence pairing a second device first (consequence).

**New words**: private key · public key · signature · ed25519 · base64 · fingerprint · SHA-256 · device key
