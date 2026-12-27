use std::rc::Rc;

#[derive(Clone)]
pub struct NativeSubtleCrypto(pub(crate) Rc<()>);

impl PartialEq for NativeSubtleCrypto {
    fn eq(&self, rhs: &Self) -> bool {
        Rc::ptr_eq(&self.0, &rhs.0)
    }
}
use crate::crypto_keys::NativeSpec;
use openssl::{
    ec::EcGroup,
    hash::MessageDigest,
    nid::Nid,
    pkey::{Id, PKey, Private, Public},
};
use std::{io, sync::Arc};
use zeroize::Zeroizing;
pub(crate) type R<T> = io::Result<T>;
pub(crate) enum Material {
    Secret(Zeroizing<Vec<u8>>),
    Private(PKey<Private>),
    Public(PKey<Public>),
}
#[derive(Clone)]
pub struct NativeCryptoKey(pub(crate) NativeSpec, pub(crate) Arc<Material>);
impl PartialEq for NativeCryptoKey {
    fn eq(&self, b: &Self) -> bool {
        Arc::ptr_eq(&self.1, &b.1)
    }
}
pub(crate) fn bad() -> io::Error {
    io::Error::other("ERR_INVALID_ARG_VALUE: Invalid cryptographic input")
}
pub(crate) fn md(name: &str) -> R<MessageDigest> {
    Ok(match name {
        "SHA-1" => MessageDigest::sha1(),
        "SHA-256" => MessageDigest::sha256(),
        "SHA-384" => MessageDigest::sha384(),
        "SHA-512" => MessageDigest::sha512(),
        _ => return Err(bad()),
    })
}
pub(crate) fn id(name: &str) -> Id {
    match name {
        "Ed25519" => Id::ED25519,
        "X25519" => Id::X25519,
        "ECDH" | "ECDSA" => Id::EC,
        _ => Id::RSA,
    }
}
pub(crate) fn group(s: &NativeSpec) -> R<EcGroup> {
    Ok(EcGroup::from_curve_name(match s.0.curve.as_deref() {
        Some("P-256") => Nid::X9_62_PRIME256V1,
        Some("P-384") => Nid::SECP384R1,
        Some("P-521") => Nid::SECP521R1,
        _ => return Err(bad()),
    })?)
}
impl NativeCryptoKey {
    pub(crate) fn secret(&self) -> R<&[u8]> {
        if let Material::Secret(v) = &*self.1 {
            Ok(v)
        } else {
            Err(bad())
        }
    }
    pub(crate) fn private(&self) -> R<&PKey<Private>> {
        if let Material::Private(v) = &*self.1 {
            Ok(v)
        } else {
            Err(bad())
        }
    }
    pub(crate) fn public(&self) -> R<PKey<Public>> {
        match &*self.1 {
            Material::Public(p) => Ok(p.clone()),
            Material::Private(p) => Ok(PKey::public_key_from_der(&p.public_key_to_der()?)?),
            _ => Err(bad()),
        }
    }
    pub(crate) fn digest(&self) -> R<MessageDigest> {
        md(self.0.0.hash.as_deref().ok_or_else(bad)?)
    }
}
pub(crate) async fn work<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tsonic_runtime::wait::work(f)
        .map_err(io::Error::other)?
        .await
}
