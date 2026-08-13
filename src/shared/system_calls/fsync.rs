use crate::Errno;
use crate::FileDescriptor as Fd;
use crate::definitions;

pub fn fsync(descriptor: Fd) -> Result<(), Errno> {
    // SAFETY: `__NR_fsync` takes a single file descriptor.
    // Linux does not dereference any user space pointers.
    let result = unsafe {
        crate::system_call!(definitions::__NR_fsync, descriptor as usize)
    };
    Errno::from_system_call(result).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system_calls::close;

    #[test]
    fn accepts_a_regular_file() {
        const MFD_CLOEXEC: usize = 1;

        // SAFETY: memfd_create takes a readable NUL-terminated name and flags.
        let result = unsafe {
            crate::system_call!(
                definitions::__NR_memfd_create,
                c"fsync".as_ptr() as usize,
                MFD_CLOEXEC
            )
        };
        let descriptor = Errno::from_system_call(result).unwrap() as Fd;

        let result = fsync(descriptor);

        // SAFETY: this test owns the descriptor returned by memfd_create.
        unsafe { close(descriptor) }.unwrap();
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn rejects_an_invalid_descriptor() {
        assert_eq!(fsync(-1), Err(Errno::EBADF));
    }
}
