use crate::{
    crypto_handles::*,
    crypto_keys::{NativeSpec, checked},
    text_base64::{decodeText, encodeBytes},
};
use openssl::{
    bn::{BigNum, BigNumContext},
    ec::{EcKey, EcPoint, PointConversionForm},
    pkey::{Id, PKey},
    rsa::Rsa,
};
use zeroize::Zeroizing;
fn raw(s: NativeSpec, b: &[u8]) -> R<NativeCryptoKey> {
    let alg = id(&s.0.name);
    let p = if alg == Id::EC {
        let g = group(&s)?;
        let mut ctx = BigNumContext::new()?;
        let point = EcPoint::from_bytes(&g, b, &mut ctx)?;
        PKey::from_ec_key(EcKey::from_public_key(&g, &point)?)?
    } else {
        PKey::public_key_from_raw_bytes(b, alg)?
    };
    checked(s, Material::Public(p))
}
fn bytes(k: &NativeCryptoKey) -> R<Vec<u8>> {
    let p = k.public()?;
    if p.id() == Id::EC {
        let ec = p.ec_key()?;
        let mut ctx = BigNumContext::new()?;
        Ok(ec
            .public_key()
            .to_bytes(ec.group(), PointConversionForm::UNCOMPRESSED, &mut ctx)?)
    } else {
        Ok(p.raw_public_key()?)
    }
}
pub fn importPublic(
    s: &NativeSpec,
    d: Vec<u8>,
) -> impl Future<Output = R<NativeCryptoKey>> + use<> {
    let s = s.clone();
    work(move || raw(s, &d))
}
pub fn exportPublic(k: &NativeCryptoKey) -> impl Future<Output = R<Vec<u8>>> + use<> {
    let k = k.clone();
    work(move || bytes(&k))
}
fn encode(b: Vec<u8>) -> String {
    encodeBytes(&Zeroizing::new(b), true)
}
pub fn exportFields(k: &NativeCryptoKey) -> impl Future<Output = R<Vec<String>>> + use<> {
    let k = k.clone();
    work(move || {
        if let Material::Secret(bytes) = &*k.1 {
            return Ok(vec![encodeBytes(bytes, true)]);
        }
        let p = k.public()?;
        let mut out = vec![];
        match p.id() {
            Id::RSA => {
                let r = p.rsa()?;
                out.extend([encode(r.n().to_vec()), encode(r.e().to_vec())]);
                if let Ok(sk) = k.private() {
                    let r = sk.rsa()?;
                    out.push(encode(r.d().to_vec()));
                    for v in [r.p(), r.q(), r.dmp1(), r.dmq1(), r.iqmp()] {
                        out.push(encode(v.ok_or_else(bad)?.to_vec()))
                    }
                }
            }
            Id::EC => {
                let b = bytes(&k)?;
                let n = (b.len() - 1) / 2;
                out.extend([
                    encodeBytes(&b[1..1 + n], true),
                    encodeBytes(&b[1 + n..], true),
                ]);
                if let Ok(sk) = k.private() {
                    out.push(encode(sk.ec_key()?.private_key().to_vec_padded(n as i32)?))
                }
            }
            _ => {
                out.push(encode(bytes(&k)?));
                if let Ok(sk) = k.private() {
                    out.push(encode(sk.raw_private_key()?))
                }
            }
        }
        Ok(out)
    })
}
pub fn importFields(
    s: &NativeSpec,
    fields: Vec<String>,
) -> impl Future<Output = R<NativeCryptoKey>> + use<> {
    let s = s.clone();
    let fields = Zeroizing::new(fields);
    work(move || {
        let decode = |i: usize| -> R<_> {
            let text = fields.get(i).ok_or_else(bad)?;
            let b = Zeroizing::new(decodeText(text, true).ok_or_else(bad)?);
            if b.is_empty() || Zeroizing::new(encodeBytes(&b, true)).as_str() != text {
                return Err(bad());
            }
            Ok(b)
        };
        let bn = |i| -> R<_> {
            let mut n = BigNum::new_secure()?;
            n.copy_from_slice(&decode(i)?)?;
            Ok(n)
        };
        let private = s.0.kind == "private";
        let alg = id(&s.0.name);
        let m = match alg {
            Id::RSA if private => {
                let r = Rsa::from_private_components(
                    bn(0)?,
                    bn(1)?,
                    bn(2)?,
                    bn(3)?,
                    bn(4)?,
                    bn(5)?,
                    bn(6)?,
                    bn(7)?,
                )?;
                Material::Private(PKey::from_rsa(r)?)
            }
            Id::RSA => Material::Public(PKey::from_rsa(Rsa::from_public_components(
                bn(0)?,
                bn(1)?,
            )?)?),
            Id::EC => {
                let g = group(&s)?;
                let mut point = EcPoint::new(&g)?;
                let mut ctx = BigNumContext::new()?;
                let x = bn(0)?;
                let y = bn(1)?;
                point.set_affine_coordinates_gfp(&g, &x, &y, &mut ctx)?;
                if private {
                    let d = bn(2)?;
                    Material::Private(PKey::from_ec_key(EcKey::from_private_components(
                        &g, &d, &point,
                    )?)?)
                } else {
                    Material::Public(PKey::from_ec_key(EcKey::from_public_key(&g, &point)?)?)
                }
            }
            _ if private => {
                let p = PKey::private_key_from_raw_bytes(&decode(1)?, alg)?;
                if p.raw_public_key()? != *decode(0)? {
                    return Err(bad());
                }
                Material::Private(p)
            }
            _ => return raw(s, &decode(0)?),
        };
        checked(s, m)
    })
}
