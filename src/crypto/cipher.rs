use crate::crypto_handles::*;
use openssl::{
    encrypt::{Decrypter, Encrypter},
    rsa::Padding,
    symm::{self, Cipher},
};
use std::sync::Arc;
#[derive(Clone)]
pub struct NativeCipher(Arc<(String, Vec<u8>, Vec<u8>, i32)>);
impl PartialEq for NativeCipher {
    fn eq(&self, b: &Self) -> bool {
        Arc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeCipher(name: &str, v: Vec<u8>, a: Vec<u8>, n: i32) -> NativeCipher {
    NativeCipher(Arc::new((name.into(), v, a, n)))
}
fn oaep(k: &NativeCryptoKey, label: &[u8], d: &[u8], enc: bool) -> R<Vec<u8>> {
    let mut out;
    if enc {
        let p = k.public()?;
        let mut c = Encrypter::new(&p)?;
        c.set_rsa_padding(Padding::PKCS1_OAEP)?;
        c.set_rsa_oaep_md(k.digest()?)?;
        c.set_rsa_mgf1_md(k.digest()?)?;
        if !label.is_empty() {
            c.set_rsa_oaep_label(label)?;
        }
        out = vec![0; c.encrypt_len(d)?];
        let n = c.encrypt(d, &mut out)?;
        out.truncate(n)
    } else {
        let mut c = Decrypter::new(k.private()?)?;
        c.set_rsa_padding(Padding::PKCS1_OAEP)?;
        c.set_rsa_oaep_md(k.digest()?)?;
        c.set_rsa_mgf1_md(k.digest()?)?;
        if !label.is_empty() {
            c.set_rsa_oaep_label(label)?;
        }
        out = vec![0; c.decrypt_len(d)?];
        let n = c.decrypt(d, &mut out)?;
        out.truncate(n)
    }
    Ok(out)
}
fn counter(c: Cipher, key: &[u8], iv: &[u8], bits: i32, d: &[u8]) -> R<Vec<u8>> {
    if !(1..=128).contains(&bits) {
        return Err(bad());
    }
    let mask = u128::MAX >> (128 - bits);
    let start = u128::from_be_bytes(iv.try_into().map_err(|_| bad())?);
    let blocks = d.len().div_ceil(16) as u128;
    if blocks.saturating_sub(1) > mask {
        return Err(bad());
    }
    let remaining = mask - (start & mask);
    if blocks.saturating_sub(1) <= remaining {
        return Ok(symm::encrypt(c, key, Some(iv), d)?);
    }
    let split = (remaining as usize + 1) * 16;
    let mut v = symm::encrypt(c, key, Some(iv), &d[..split])?;
    v.extend(symm::encrypt(
        c,
        key,
        Some(&(start & !mask).to_be_bytes()),
        &d[split..],
    )?);
    Ok(v)
}
fn key_wrap(index: usize, key: &[u8], data: &[u8], encrypt: bool) -> R<Vec<u8>> {
    use openssl::{
        cipher::Cipher,
        cipher_ctx::{CipherCtx, CipherCtxFlags},
    };
    if !data.len().is_multiple_of(8)
        || data.len() < if encrypt { 16 } else { 24 }
        || data.len() > i32::MAX as usize - 8
    {
        return Err(bad());
    }
    let cipher = [
        Cipher::aes_128_wrap(),
        Cipher::aes_192_wrap(),
        Cipher::aes_256_wrap(),
    ][index];
    let mut ctx = CipherCtx::new()?;
    ctx.set_flags(CipherCtxFlags::FLAG_WRAP_ALLOW);
    if encrypt {
        ctx.encrypt_init(Some(cipher), Some(key), None)?;
    } else {
        ctx.decrypt_init(Some(cipher), Some(key), None)?;
    }
    let mut out = Vec::new();
    ctx.cipher_update_vec(data, &mut out)?;
    ctx.cipher_final_vec(&mut out)?;
    Ok(out)
}

pub fn cipherBytes(
    i: &NativeCipher,
    k: &NativeCryptoKey,
    d: Vec<u8>,
    enc: bool,
) -> impl Future<Output = R<Vec<u8>>> + use<> {
    let (i, k) = (i.clone(), k.clone());
    async move {
        work(move || {
            let (name, v, a, n) = &*i.0;
            if name == "RSA-OAEP" {
                return oaep(&k, a, &d, enc);
            }
            let key = k.secret()?;
            let index = match key.len() {
                16 => 0,
                24 => 1,
                32 => 2,
                _ => return Err(bad()),
            };
            match name.as_str() {
                "AES-KW" => key_wrap(index, key, &d, enc),
                "AES-CBC" => {
                    let c = [
                        Cipher::aes_128_cbc(),
                        Cipher::aes_192_cbc(),
                        Cipher::aes_256_cbc(),
                    ][index];
                    Ok(if enc {
                        symm::encrypt(c, key, Some(v), &d)?
                    } else {
                        symm::decrypt(c, key, Some(v), &d)?
                    })
                }
                "AES-CTR" => counter(
                    [
                        Cipher::aes_128_ctr(),
                        Cipher::aes_192_ctr(),
                        Cipher::aes_256_ctr(),
                    ][index],
                    key,
                    v,
                    *n,
                    &d,
                ),
                "AES-GCM" => {
                    let c = [
                        Cipher::aes_128_gcm(),
                        Cipher::aes_192_gcm(),
                        Cipher::aes_256_gcm(),
                    ][index];
                    let size = (*n / 8) as usize;
                    if enc {
                        let mut tag = vec![0; size];
                        let mut out = symm::encrypt_aead(c, key, Some(v), a, &d, &mut tag)?;
                        out.extend(tag);
                        Ok(out)
                    } else {
                        let (b, tag) = d.split_at(d.len().checked_sub(size).ok_or_else(bad)?);
                        Ok(symm::decrypt_aead(c, key, Some(v), a, b, tag)?)
                    }
                }
                _ => Err(bad()),
            }
        })
        .await
        .map_err(|_| bad())
    }
}
