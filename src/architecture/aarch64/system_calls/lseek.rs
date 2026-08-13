use crate::Errno;
use crate::FileDescriptor as Fd;
use crate::definitions;

pub fn lseek(descriptor: Fd, offset: i64, whence: u32) -> Result<i64, Errno> {
    // SAFETY: `__NR_lseek` takes three scalar arguments.
    // The signed 64-bit offset fits in one register.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_lseek,
            descriptor as usize,
            offset as usize,
            whence as usize
        )
    };
    Errno::from_system_call(result).map(|offset| offset as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::{SEEK_CUR, SEEK_END, SEEK_SET};
    use crate::system_calls::{close, write};

    #[test]
    fn seeks_with_signed_64_bit_offsets() {
        const MEMFD_CREATE: usize = 279;
        const MFD_CLOEXEC: usize = 1;

        // SAFETY: memfd_create takes a readable NUL-terminated name and flags.
        let result =
            unsafe { crate::system_call!(MEMFD_CREATE, c"lseek".as_ptr() as usize, MFD_CLOEXEC) };
        let descriptor = Errno::from_system_call(result).unwrap() as Fd;

        // Give SEEK_SET and SEEK_END different starting points.
        // SAFETY: the byte is readable and this test owns the descriptor.
        let written = unsafe { write(descriptor, b"x".as_ptr(), 1) };

        let distance = 1_i64 << 32;
        let absolute = lseek(descriptor, distance + 7, SEEK_SET);
        let relative = lseek(descriptor, -distance, SEEK_CUR);
        let end = lseek(descriptor, 0, SEEK_END);

        // SAFETY: this test owns the descriptor returned by memfd_create.
        unsafe { close(descriptor) }.unwrap();
        assert_eq!(written, Ok(1));
        assert_eq!(absolute, Ok(distance + 7));
        assert_eq!(relative, Ok(7));
        assert_eq!(end, Ok(1));
    }

    #[test]
    fn rejects_an_invalid_descriptor() {
        assert_eq!(lseek(-1, 0, SEEK_SET), Err(Errno::EBADF));
    }
}
