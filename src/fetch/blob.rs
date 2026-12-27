use std::sync::Arc;
#[derive(Clone)]
pub struct NativeBlob {
    data: Arc<Vec<u8>>,
    start: usize,
    end: usize,
    media: String,
}
impl PartialEq for NativeBlob {
    fn eq(&self, b: &Self) -> bool {
        Arc::ptr_eq(&self.data, &b.data)
            && self.start == b.start
            && self.end == b.end
            && self.media == b.media
    }
}
pub fn storeBytes(data: Vec<u8>, media: &str) -> NativeBlob {
    NativeBlob {
        start: 0,
        end: data.len(),
        data: Arc::new(data),
        media: media.to_owned(),
    }
}
pub fn byteRange(blob: &NativeBlob, start: i64, end: i64, media: &str) -> NativeBlob {
    // Tsonic sliceBounds normalized both endpoints within the current view.
    NativeBlob {
        data: blob.data.clone(),
        start: blob.start + start as usize,
        end: blob.start + end as usize,
        media: media.to_owned(),
    }
}
pub fn byteCount(blob: &NativeBlob) -> i64 {
    (blob.end - blob.start) as i64
}
pub fn readBytes(blob: &NativeBlob) -> Vec<u8> {
    blob.data[blob.start..blob.end].to_vec()
}
pub fn mediaTypeOf(blob: &NativeBlob) -> String {
    blob.media.clone()
}
