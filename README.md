# ZipPseudoEnc

ZipPseudoEnc is a lightweight tool designed for CTF (Capture The Flag) participants to handle ZIP pseudo-encryption (also known as "fake encryption"). It works by directly modifying the encryption bit in the ZIP file's Central Directory Header.

## Features

- **Fake Encrypt (`e`)**: Set the encryption bit in the Central Directory Header, making standard ZIP tools believe the file is password-protected.
- **Recover (`r`)**: Unset the encryption bit to recover files from pseudo-encrypted ZIP archives without needing a password.

## Installation

Ensure you have [Rust](https://www.rust-lang.org/) and `cargo` installed.

1. Clone the repository:

   ```bash
   git clone https://github.com/vkkkv/ZipPseudoEnc.git
   cd ZipPseudoEnc
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

The executable will be located at `target/release/zip_pseudo_enc`.

## Usage

```bash
./zip_pseudo_enc [-e | -r] <file>
```

### Options:

- `-e`, `--encrypt`: Perform fake encryption (set encryption bit).
- `-r`, `--recover`: Recover a pseudo-encrypted ZIP (unset encryption bit).

### Example:

To recover a pseudo-encrypted file:

```bash
./zip_pseudo_enc -r secret.zip
```

To fake encrypt a file:

```bash
./zip_pseudo_enc -e normal.zip
```

## How it Works

The tool searches for the Central Directory File Header signature (`0x504B0102`) and toggles the bit 0 of the General Purpose Bit Flag at offset 8. This method is effective because many ZIP parsers rely on the Central Directory Header to determine if a file is encrypted, even if the Local File Header suggests otherwise.

## License

Licensed under GPLv3
