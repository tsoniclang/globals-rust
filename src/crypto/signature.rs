use crate::crypto_handles::*;
use openssl::{
    bn::BigNum,
    ecdsa::EcdsaSig,
    memcmp,
    pkey::PKey,
    rsa::Padding,
    sign::{RsaPssSaltlen, Signer, Verifier},
};
use std::sync::Arc;
fn mac(k: &NativeCryptoKey, data: &[u8]) -> R<Vec<u8>> {
    let p = PKey::hmac(k.secret()?)?;
    let mut s = Signer::new(k.digest()?, &p)?;
    Ok(s.sign_oneshot_to_vec(data)?)
}
pub fn signMac(k: &NativeCryptoKey, d: Vec<u8>) -> impl Future<Output = R<Vec<u8>>> + use<> {
    let k = k.clone();
    work(move || mac(&k, &d))
}
pub fn verifyMac(
    k: &NativeCryptoKey,
    d: Vec<u8>,
    sig: Vec<u8>,
) -> impl Future<Output = R<bool>> + use<> {
    let k = k.clone();
    work(move || {
        let b = mac(&k, &d)?;
        Ok(b.len() == sig.len() && memcmp::eq(&b, &sig))
    })
}
#[derive(Clone)]
pub struct SigningInput(Arc<(NativeCryptoKey, String, i32)>);
impl PartialEq for SigningInput {
    fn eq(&self, b: &Self) -> bool {
        Arc::ptr_eq(&self.0, &b.0)
    }
}
pub fn signing(k: &NativeCryptoKey, hash: &str, salt: i32) -> SigningInput {
    SigningInput(Arc::new((k.clone(), hash.into(), salt)))
}
macro_rules! configure {
    ($s:ident,$k:ident,$salt:ident) => {
        if $k.0.0.name == "RSA-PSS" {
            $s.set_rsa_padding(Padding::PKCS1_PSS)?;
            $s.set_rsa_pss_saltlen(RsaPssSaltlen::custom(*$salt))?;
        }
    };
}
pub fn sign(i: &SigningInput, d: Vec<u8>) -> impl Future<Output = R<Vec<u8>>> + use<> {
    let i = i.clone();
    work(move || {
        let (k, h, salt) = &*i.0;
        let p = k.private()?;
        let mut s = if k.0.0.name == "Ed25519" {
            Signer::new_without_digest(p)?
        } else {
            Signer::new(md(h)?, p)?
        };
        configure!(s, k, salt);
        let sig = s.sign_oneshot_to_vec(&d)?;
        if k.0.0.name != "ECDSA" {
            return Ok(sig);
        }
        let sig = EcdsaSig::from_der(&sig)?;
        let n = p.bits().div_ceil(8) as i32;
        let mut out = sig.r().to_vec_padded(n)?;
        out.extend(sig.s().to_vec_padded(n)?);
        Ok(out)
    })
}
pub fn verify(
    i: &SigningInput,
    mut sig: Vec<u8>,
    d: Vec<u8>,
) -> impl Future<Output = R<bool>> + use<> {
    let i = i.clone();
    work(move || {
        let (k, h, salt) = &*i.0;
        let p = k.public()?;
        let mut s = if k.0.0.name == "Ed25519" {
            Verifier::new_without_digest(&p)?
        } else {
            Verifier::new(md(h)?, &p)?
        };
        configure!(s, k, salt);
        if k.0.0.name == "ECDSA" {
            let n = p.bits().div_ceil(8) as usize;
            if sig.len() != n * 2 {
                return Ok(false);
            }
            sig = EcdsaSig::from_private_components(
                BigNum::from_slice(&sig[..n])?,
                BigNum::from_slice(&sig[n..])?,
            )?
            .to_der()?;
        }
        Ok(s.verify_oneshot(&sig, &d)?)
    })
}
