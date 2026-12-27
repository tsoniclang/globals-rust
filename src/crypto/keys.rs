use crate::crypto_handles::*;
use openssl::{
    bn::BigNum,
    ec::EcKey,
    pkey::{Id, PKey},
    rand::rand_bytes,
    rsa::Rsa,
};
use std::sync::Arc;
use zeroize::Zeroizing;
#[derive(Clone)]
pub(crate) struct Spec {
    pub name: String,
    pub hash: Option<String>,
    pub curve: Option<String>,
    pub length: Option<i32>,
    pub kind: String,
    pub extract: bool,
    pub usages: Vec<String>,
}
#[derive(Clone)]
pub struct NativeSpec(pub(crate) Arc<Spec>);
impl PartialEq for NativeSpec {
    fn eq(&self, b: &Self) -> bool {
        Arc::ptr_eq(&self.0, &b.0)
    }
}
pub fn nativeSpec(
    name: &str,
    hash: Option<String>,
    curve: Option<String>,
    length: Option<i32>,
) -> NativeSpec {
    NativeSpec(Arc::new(Spec {
        name: name.into(),
        hash,
        curve,
        length,
        kind: String::new(),
        extract: false,
        usages: vec![],
    }))
}
pub fn nativePolicy(s: &NativeSpec, kind: &str, extract: bool, usages: Vec<String>) -> NativeSpec {
    NativeSpec(Arc::new(Spec {
        kind: kind.into(),
        extract,
        usages,
        ..(*s.0).clone()
    }))
}
pub fn keyType(k: &NativeCryptoKey) -> String {
    k.0.0.kind.clone()
}
pub fn keyName(k: &NativeCryptoKey) -> String {
    k.0.0.name.clone()
}
pub fn keyHash(k: &NativeCryptoKey) -> Option<String> {
    k.0.0.hash.clone()
}
pub fn keyLength(k: &NativeCryptoKey) -> Option<i32> {
    k.0.0.length
}
pub fn keyCurve(k: &NativeCryptoKey) -> Option<String> {
    k.0.0.curve.clone()
}
pub fn keyUsages(k: &NativeCryptoKey) -> Vec<String> {
    k.0.0.usages.clone()
}
pub fn keyExtractable(k: &NativeCryptoKey) -> bool {
    k.0.0.extract
}
pub fn keyModulus(k: &NativeCryptoKey) -> Option<i32> {
    Some(k.public().ok()?.rsa().ok()?.n().num_bits())
}
pub fn keyExponent(k: &NativeCryptoKey) -> Option<Vec<u8>> {
    Some(k.public().ok()?.rsa().ok()?.e().to_vec())
}
pub(crate) fn secret(s: NativeSpec, b: Zeroizing<Vec<u8>>) -> NativeCryptoKey {
    NativeCryptoKey(s, Arc::new(Material::Secret(b)))
}
pub fn generateSecret(s: &NativeSpec) -> impl Future<Output = R<NativeCryptoKey>> + use<> {
    let s = s.clone();
    work(move || {
        let n = s.0.length.ok_or_else(bad)?;
        if n <= 0 || n % 8 != 0 {
            return Err(bad());
        }
        let mut b = Zeroizing::new(vec![0; (n / 8) as usize]);
        rand_bytes(&mut b)?;
        Ok(secret(s, b))
    })
}
pub fn importSecret(
    s: &NativeSpec,
    data: Vec<u8>,
) -> impl Future<Output = R<NativeCryptoKey>> + use<> {
    let s = s.clone();
    let b = Zeroizing::new(data);
    work(move || Ok(secret(s, b)))
}
pub fn exportSecret(k: &NativeCryptoKey) -> impl Future<Output = R<Vec<u8>>> + use<> {
    let k = k.clone();
    work(move || Ok(k.secret()?.to_vec()))
}
#[derive(Clone)]
pub struct NativePair(NativeCryptoKey, NativeCryptoKey);
impl PartialEq for NativePair {
    fn eq(&self, b: &Self) -> bool {
        self.0 == b.0
    }
}
pub fn publicHandle(p: &NativePair) -> NativeCryptoKey {
    p.0.clone()
}
pub fn privateHandle(p: &NativePair) -> NativeCryptoKey {
    p.1.clone()
}
pub fn generatePair(
    a: &NativeSpec,
    b: &NativeSpec,
    n: i32,
    e: Vec<u8>,
) -> impl Future<Output = R<NativePair>> + use<> {
    let (a, b) = (a.clone(), b.clone());
    work(move || {
        let p = match id(&a.0.name) {
            Id::ED25519 => PKey::generate_ed25519()?,
            Id::X25519 => PKey::generate_x25519()?,
            Id::EC => {
                let g = group(&a)?;
                PKey::from_ec_key(EcKey::generate(&g)?)?
            }
            _ => {
                let exp = BigNum::from_slice(&e)?;
                PKey::from_rsa(Rsa::generate_with_e(
                    n.try_into().map_err(|_| bad())?,
                    &exp,
                )?)?
            }
        };
        let public = PKey::public_key_from_der(&p.public_key_to_der()?)?;
        Ok(NativePair(
            NativeCryptoKey(a, Arc::new(Material::Public(public))),
            NativeCryptoKey(b, Arc::new(Material::Private(p))),
        ))
    })
}
pub(crate) fn checked(s: NativeSpec, m: Material) -> R<NativeCryptoKey> {
    let k = NativeCryptoKey(s, Arc::new(m));
    let p = k.public()?;
    if p.id() != id(&k.0.0.name) {
        return Err(bad());
    }
    if p.id() == Id::EC {
        let ec = p.ec_key()?;
        ec.check_key()?;
        if ec.group().curve_name() != group(&k.0)?.curve_name() {
            return Err(bad());
        }
        if let Ok(private) = k.private() {
            private.ec_key()?.check_key()?;
        }
    }
    if p.id() == Id::RSA
        && let Ok(private) = k.private()
        && !private.rsa()?.check_key()?
    {
        return Err(bad());
    }
    Ok(k)
}
pub fn importDer(
    s: &NativeSpec,
    data: Vec<u8>,
) -> impl Future<Output = R<NativeCryptoKey>> + use<> {
    let s = s.clone();
    let data = Zeroizing::new(data);
    work(move || {
        let m = if s.0.kind == "public" {
            Material::Public(PKey::public_key_from_der(&data)?)
        } else {
            Material::Private(PKey::private_key_from_pkcs8(&data)?)
        };
        checked(s, m)
    })
}
pub fn exportDer(k: &NativeCryptoKey) -> impl Future<Output = R<Vec<u8>>> + use<> {
    let k = k.clone();
    work(move || {
        Ok(if let Ok(p) = k.private() {
            p.private_key_to_pkcs8()?
        } else {
            k.public()?.public_key_to_der()?
        })
    })
}
