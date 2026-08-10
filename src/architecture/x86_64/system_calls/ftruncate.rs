use crate::Errno;
use crate::FileDescriptor as Fd;
use crate::definitions;

pub fn ftruncate(descriptor: Fd, length: i64) -> Result<(), Errno> {
    // SAFETY: `__NR_ftruncate` takes two scalar arguments.
    // The signed 64-bit length fits in one register.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_ftruncate,
            descriptor as usize,
            length as usize
        )
    };
    Errno::from_system_call(result).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::SEEK_END;
    use crate::system_calls::{close, lseek};

    #[test]
    fn sets_the_file_size_with_a_signed_64_bit_length() {
        const MEMFD_CREATE: usize = 319;
        const MFD_CLOEXEC: usize = 1;

        // SAFETY: memfd_create takes a readable NUL-terminated name and flags.
        let result = unsafe {
            crate::system_call!(MEMFD_CREATE, c"ftruncate".as_ptr() as usize, MFD_CLOEXEC)
        };
        let descriptor = Errno::from_system_call(result).unwrap() as Fd;

        let resized = ftruncate(descriptor, 7);
        let size = lseek(descriptor, 0, SEEK_END);

        // Losing the high 32 bits would turn this negative length into zero.
        let negative = ftruncate(descriptor, -(1_i64 << 32));

        // SAFETY: this test owns the descriptor returned by memfd_create.
        unsafe { close(descriptor) }.unwrap();
        assert_eq!(resized, Ok(()));
        assert_eq!(size, Ok(7));
        assert_eq!(negative, Err(Errno::EINVAL));
    }

    #[test]
    fn rejects_an_invalid_descriptor() {
        assert_eq!(ftruncate(-1, 0), Err(Errno::EBADF));
    }
}
