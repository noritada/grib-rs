use std::ffi::c_void;

use openjpeg_sys as opj;

use crate::DecodeError;

struct Slice<'a> {
    offset: usize,
    buf: &'a [u8],
}

impl<'a> Slice<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { offset: 0, buf }
    }

    fn remaining(&self) -> usize {
        self.buf.len() - self.offset
    }

    fn seek(&mut self, new_offset: usize) -> usize {
        self.offset = self.buf.len().min(new_offset);
        self.offset
    }

    fn consume(&mut self, nb_bytes: usize) -> usize {
        let new_offset = self.offset.saturating_add(nb_bytes);
        self.seek(new_offset)
    }

    fn read_into(&mut self, out_buffer: &mut [u8]) -> Option<usize> {
        let remaining = self.remaining();
        if remaining == 0 {
            return None;
        }

        let nb_bytes_read = std::cmp::min(remaining, out_buffer.len());
        let offset = self.offset;
        let end_off = self.consume(nb_bytes_read);
        out_buffer[0..nb_bytes_read].copy_from_slice(&self.buf[offset..end_off]);

        Some(nb_bytes_read)
    }
}

extern "C" fn buf_read_stream_read_fn(
    p_buffer: *mut c_void,
    nb_bytes: usize,
    p_data: *mut c_void,
) -> usize {
    if p_buffer.is_null() || nb_bytes == 0 {
        return usize::MAX;
    }

    let slice = unsafe { &mut *(p_data as *mut Slice) };
    let out_buf = unsafe { std::slice::from_raw_parts_mut(p_buffer as *mut u8, nb_bytes) };
    slice.read_into(out_buf).unwrap_or(usize::MAX)
}

extern "C" fn buf_read_stream_skip_fn(nb_bytes: i64, p_data: *mut c_void) -> i64 {
    let slice = unsafe { &mut *(p_data as *mut Slice) };
    let offset = slice.offset;
    let Ok(nb_bytes) = usize::try_from(nb_bytes) else {
        return -1;
    };
    let skipped = slice.consume(nb_bytes) - offset;
    if skipped == 0 && nb_bytes != 0 {
        -1
    } else {
        skipped as i64
    }
}

extern "C" fn buf_read_stream_seek_fn(nb_bytes: i64, p_data: *mut c_void) -> i32 {
    let slice = unsafe { &mut *(p_data as *mut Slice) };
    let seek_offset = nb_bytes as usize;
    let new_offset = slice.seek(seek_offset);

    i32::from(seek_offset == new_offset)
}

extern "C" fn buf_read_stream_free_fn(p_data: *mut c_void) {
    let ptr = p_data as *mut Slice;
    drop(unsafe { Box::from_raw(ptr) })
}

pub(crate) struct Stream(*mut opj::opj_stream_t);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_callbacks_read_and_reposition() {
        let mut slice = Slice::new(&[10, 20, 30, 40, 50]);
        let data = (&mut slice as *mut Slice).cast();
        let mut out = [0u8; 2];
        let buffer = out.as_mut_ptr().cast();

        assert_eq!(buf_read_stream_read_fn(buffer, 0, data), usize::MAX);
        assert_eq!(buf_read_stream_seek_fn(1, data), 1);
        assert_eq!(buf_read_stream_skip_fn(2, data), 2);
        assert_eq!(buf_read_stream_read_fn(buffer, 2, data), 2);
        assert_eq!(out, [40, 50]);
        assert_eq!(buf_read_stream_read_fn(buffer, 2, data), usize::MAX);
        assert_eq!(buf_read_stream_skip_fn(1, data), -1);
        assert_eq!(buf_read_stream_skip_fn(0, data), 0);
        assert_eq!(buf_read_stream_seek_fn(6, data), 0);
        assert_eq!(buf_read_stream_seek_fn(4, data), 1);
        assert_eq!(buf_read_stream_skip_fn(-1, data), -1);
        assert_eq!(buf_read_stream_skip_fn(2, data), 1);
    }

    #[test]
    fn slice_reads_after_seeking_and_stops_at_eof() {
        let mut slice = Slice::new(&[1, 2, 3]);
        let mut out = [0; 2];

        assert_eq!(slice.read_into(&mut out), Some(2));
        assert_eq!(out, [1, 2]);
        assert_eq!(slice.seek(0), 0);
        assert_eq!(slice.read_into(&mut out), Some(2));
        assert_eq!(out, [1, 2]);
        assert_eq!(slice.read_into(&mut out), Some(1));
        assert_eq!(out[0], 3);
        assert_eq!(slice.read_into(&mut out), None);
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            opj::opj_stream_destroy(self.0);
        }
    }
}

impl Stream {
    pub(crate) fn from_bytes(buf: &[u8]) -> Result<Self, DecodeError> {
        let len = buf.len();
        let data = Box::new(Slice::new(buf));

        unsafe {
            let stream = opj::opj_stream_default_create(1);
            opj::opj_stream_set_read_function(stream, Some(buf_read_stream_read_fn));
            opj::opj_stream_set_skip_function(stream, Some(buf_read_stream_skip_fn));
            opj::opj_stream_set_seek_function(stream, Some(buf_read_stream_seek_fn));
            opj::opj_stream_set_user_data_length(stream, len as u64);
            opj::opj_stream_set_user_data(
                stream,
                Box::into_raw(data) as *mut c_void,
                Some(buf_read_stream_free_fn),
            );

            Ok(Self(stream))
        }
    }

    pub(crate) fn as_ptr(&self) -> *mut opj::opj_stream_t {
        self.0
    }
}
