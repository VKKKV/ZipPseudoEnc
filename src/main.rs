/*
 * ZipPseudoEnc - A tool to perform or recover from ZIP pseudo-encryption.
 * Copyright (C) 2026 vkkkv
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use memmap2::MmapMut;
use std::env;
use std::fs::OpenOptions;
use std::path::Path;
use std::process;

/// Central Directory File Header Signature: 0x504B0102 (PK\x01\x02)
const CEN_SIG: [u8; 4] = [0x50, 0x4B, 0x01, 0x02];

fn main() {
    let args: Vec<String> = env::args().collect();
    let program_name = args.get(0).map(|s| Path::new(s).file_name().unwrap_or_default().to_string_lossy().into_owned()).unwrap_or_else(|| "ZipPseudoEnc".to_string());

    if args.len() != 3 {
        print_usage(&program_name);
        process::exit(1);
    }

    let option = &args[1];
    let file_path = &args[2];

    if option != "e" && option != "r" {
        eprintln!("Error: Invalid option '{}'", option);
        print_usage(&program_name);
        process::exit(1);
    }

    if let Err(e) = operate(file_path, option) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }

    println!("Operation completed successfully.");
}

/// Modifies the ZIP central directory headers to toggle the encryption bit.
fn operate<P: AsRef<Path>>(path: P, method: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = OpenOptions::new().read(true).write(true).open(path)?;

    // Memory mapping the file for direct modification.
    let mut mmap = unsafe { MmapMut::map_mut(&file)? };
    let len = mmap.len();

    let mut i = 0;
    let mut count = 0;
    while i <= len.saturating_sub(10) {
        // Search for the Central Directory Header signature (PK\x01\x02)
        if mmap[i..].starts_with(&CEN_SIG) {
            // Offset 8 in the Central Directory Header is the General Purpose Bit Flag (2 bytes).
            // Bit 0 is the encryption flag.
            match method {
                "r" => {
                    // Recover: unset encryption bit (bit 0 of the first byte).
                    mmap[i + 8] &= !0x01;
                }
                "e" => {
                    // Fake Encrypt: set encryption bit (bit 0 of the first byte).
                    mmap[i + 8] |= 0x01;
                }
                _ => unreachable!(),
            }
            count += 1;
            // Skip the signature and the flag bytes to continue searching.
            i += 46; // Minimum size of Central Directory Header
        } else {
            i += 1;
        }
    }
    
    mmap.flush()?;
    println!("Processed {} central directory headers.", count);
    Ok(())
}

fn print_usage(program_name: &str) {
    println!(
        r#"Usage: {} <option> <file>

Options:
    r : recover a PKZip (unset encryption bit)
    e : perform fake encryption (set encryption bit)"#,
        program_name
    );
}
