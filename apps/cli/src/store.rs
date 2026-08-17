use anyhow::{Context, Result};
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Credentials {
    pub penpot_url: Option<String>,
    pub penpot_token: Option<String>,
    pub github_token: Option<String>,
}

impl Credentials {
    pub fn new() -> Self {
        Self {
            penpot_url: None,
            penpot_token: None,
            github_token: None,
        }
    }
}

pub struct CredentialStore {
    path: PathBuf,
    key: [u8; 32],
}

impl CredentialStore {
    pub fn new() -> Result<Self> {
        let dir = dirs::home_dir()
            .context("Cannot determine home directory")?
            .join(".valoric");
        fs::create_dir_all(&dir)?;
        let path = dir.join("credentials.enc");

        let key_path = dir.join(".key");
        let key = if key_path.exists() {
            let bytes = fs::read(&key_path)?;
            let mut k = [0u8; 32];
            k.copy_from_slice(&bytes);
            k
        } else {
            let mut k = [0u8; 32];
            rand::thread_rng().fill(&mut k);
            fs::write(&key_path, &k)?;
            k
        };

        Ok(Self { path, key })
    }

    pub fn load(&self) -> Result<Credentials> {
        if !self.path.exists() {
            return Ok(Credentials::new());
        }
        let data = fs::read(&self.path)?;
        let decrypted = self.decrypt(&data)?;
        let creds: Credentials = serde_json::from_slice(&decrypted)?;
        Ok(creds)
    }

    pub fn save(&self, creds: &Credentials) -> Result<()> {
        let json = serde_json::to_vec(creds)?;
        let encrypted = self.encrypt(&json)?;
        fs::write(&self.path, encrypted)?;
        Ok(())
    }

    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| anyhow::anyhow!("Cipher init failed: {}", e))?;
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher.encrypt(nonce, plaintext)
            .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;
        let mut result = nonce_bytes.to_vec();
        result.extend_from_slice(&ciphertext);
        Ok(result)
    }

    fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>> {
        if data.len() < 12 {
            anyhow::bail!("Invalid credential file");
        }
        let (nonce_bytes, ciphertext) = data.split_at(12);
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| anyhow::anyhow!("Cipher init failed: {}", e))?;
        let nonce = Nonce::from_slice(nonce_bytes);
        let plaintext = cipher.decrypt(nonce, ciphertext)
            .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))?;
        Ok(plaintext)
    }
}
