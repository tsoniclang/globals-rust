use crate::crypto_handles::NativeSubtleCrypto;
use openssl::{
    hash::{MessageDigest, hash},
    rand::rand_bytes,
};
use std::{io, rc::Rc};
use tsonic_runtime::wait;
pub fn nativeSubtle() -> NativeSubtleCrypto {
    NativeSubtleCrypto(Rc::new(()))
}
pub fn fillRandom(bytes: &mut [u8]) -> io::Result<()> {
    if bytes.len() > 65536 {
        return Err(io::Error::other(
            "QuotaExceededError: Random byte limit exceeded",
        ));
    }
    Ok(rand_bytes(bytes)?)
}
/// tsonic:loop
pub fn digestBytes(
    algorithm: &str,
    data: Vec<u8>,
) -> impl Future<Output = io::Result<Vec<u8>>> + use<> {
    let name = algorithm.to_owned();
    async move {
        wait::work(move || {
            let kind = match name.as_str() {
                "SHA-1" => MessageDigest::sha1(),
                "SHA-256" => MessageDigest::sha256(),
                "SHA-384" => MessageDigest::sha384(),
                "SHA-512" => MessageDigest::sha512(),
                _ => return Err(io::Error::other("NotSupportedError: Unsupported digest")),
            };
            Ok(hash(kind, &data)?.to_vec())
        })
        .map_err(io::Error::other)?
        .await
    }
}
