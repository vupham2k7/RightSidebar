//! Windows DPAPI encryption provider for the local password vault.

use std::ptr::{copy_nonoverlapping, null_mut};

use rightsidebar_core::vault::{VaultCipher, VaultError};
use windows::Win32::Foundation::LocalFree;
use windows::Win32::Foundation::HLOCAL;
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

const ENTROPY: &[u8] = b"RightSidebar.Win11.DPAPI.Vault.v1";

pub struct DpapiCipher;

impl VaultCipher for DpapiCipher {
    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, VaultError> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: plaintext.len() as u32,
            pbData: plaintext.as_ptr() as *mut u8,
        };
        let entropy = CRYPT_INTEGER_BLOB {
            cbData: ENTROPY.len() as u32,
            pbData: ENTROPY.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptProtectData(
                &input,
                None,
                Some(&entropy),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|e| VaultError::Cipher(e.to_string()))?;
            let mut out = vec![0u8; output.cbData as usize];
            if !output.pbData.is_null() && output.cbData > 0 {
                copy_nonoverlapping(output.pbData, out.as_mut_ptr(), output.cbData as usize);
                let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
            }
            Ok(out)
        }
    }

    fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, VaultError> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: ciphertext.len() as u32,
            pbData: ciphertext.as_ptr() as *mut u8,
        };
        let entropy = CRYPT_INTEGER_BLOB {
            cbData: ENTROPY.len() as u32,
            pbData: ENTROPY.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptUnprotectData(
                &input,
                Some(null_mut()),
                Some(&entropy),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|e| VaultError::Cipher(e.to_string()))?;
            let mut out = vec![0u8; output.cbData as usize];
            if !output.pbData.is_null() && output.cbData > 0 {
                copy_nonoverlapping(output.pbData, out.as_mut_ptr(), output.cbData as usize);
                let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
            }
            Ok(out)
        }
    }
}
