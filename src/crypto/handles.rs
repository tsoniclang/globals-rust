use std::rc::Rc;

#[derive(Clone)]
pub struct NativeSubtleCrypto(pub(crate) Rc<()>);

impl PartialEq for NativeSubtleCrypto {
    fn eq(&self, rhs: &Self) -> bool {
        Rc::ptr_eq(&self.0, &rhs.0)
    }
}
