use crate::{
    crypto_handles::*,
    crypto_keys::{NativeSpec, secret},
};
use openssl::{derive::Deriver, pkcs5, pkey::Id, pkey_ctx::PkeyCtx};
use std::sync::Arc;
use zeroize::Zeroizing;
enum Input {
    Peer(NativeCryptoKey),
    Params(String, Vec<u8>, Vec<u8>, i32),
}
#[derive(Clone)]
pub struct NativeDerivation(Arc<Input>);
impl PartialEq for NativeDerivation {
    fn eq(&self, b: &Self) -> bool {
        Arc::ptr_eq(&self.0, &b.0)
    }
}
pub fn keyInput(h: &str, salt: Vec<u8>, info: Vec<u8>, n: i32) -> NativeDerivation {
    NativeDerivation(Arc::new(Input::Params(h.into(), salt, info, n)))
}
pub fn peerInput(p: &NativeCryptoKey) -> NativeDerivation {
    NativeDerivation(Arc::new(Input::Peer(p.clone())))
}
fn derive(i: NativeDerivation, k: NativeCryptoKey, length: i32) -> R<Zeroizing<Vec<u8>>> {
    if length < 0 {
        return Err(bad());
    }
    let n = (length as usize).div_ceil(8);
    let mut out = Zeroizing::new(vec![0; n]);
    match &*i.0 {
        Input::Peer(p) => {
            let public = p.public()?;
            let mut d = Deriver::new(k.private()?)?;
            d.set_peer(&public)?;
            let b = Zeroizing::new(d.derive_to_vec()?);
            out.copy_from_slice(b.get(..n).ok_or_else(bad)?);
        }
        Input::Params(h, salt, info, count) => {
            if k.0.0.name == "PBKDF2" {
                if *count <= 0 {
                    return Err(bad());
                }
                pkcs5::pbkdf2_hmac(k.secret()?, salt, *count as usize, md(h)?, &mut out)?;
            } else {
                let mut c = PkeyCtx::new_id(Id::HKDF)?;
                c.derive_init()?;
                c.set_hkdf_md(openssl::md::Md::from_nid(md(h)?.type_()).ok_or_else(bad)?)?;
                c.set_hkdf_salt(salt)?;
                c.set_hkdf_key(k.secret()?)?;
                c.add_hkdf_info(info)?;
                c.derive(Some(&mut out))?;
            }
        }
    }
    if length % 8 != 0 {
        out[n - 1] &= 255 << (8 - length % 8)
    }
    Ok(out)
}
pub fn bits(
    i: &NativeDerivation,
    k: &NativeCryptoKey,
    n: i32,
) -> impl Future<Output = R<Vec<u8>>> + use<> {
    let (i, k) = (i.clone(), k.clone());
    work(move || Ok(std::mem::take(&mut *derive(i, k, n)?)))
}
pub fn derived(
    i: &NativeDerivation,
    k: &NativeCryptoKey,
    s: &NativeSpec,
) -> impl Future<Output = R<NativeCryptoKey>> + use<> {
    let (i, k, s) = (i.clone(), k.clone(), s.clone());
    work(move || {
        let b = derive(i, k, s.0.length.ok_or_else(bad)?)?;
        Ok(secret(s, b))
    })
}
