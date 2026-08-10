use core::ffi::c_char;

use crate::Errno;
use crate::FileDescriptor as Fd;
use crate::definitions;

pub unsafe fn openat(
    directory: Fd,
    path: *const c_char,
    flags: i32,
    mode: u32,
) -> Result<Fd, Errno> {
    // SAFETY: `__NR_openat` takes these four arguments. The caller
    // is responsible for any reads Linux performs through `path`.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_openat,
            directory as usize,
            path as usize,
            flags as usize,
            mode as usize
        )
    };
    Errno::from_system_call(result).map(|descriptor| descriptor as Fd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::{O_CLOEXEC, O_DIRECTORY, O_PATH, O_RDONLY, O_WRONLY};
    use crate::system_calls::close;

    #[test]
    fn opens_a_directory_and_uses_it_for_relative_lookup() {
        let flags = O_PATH | O_DIRECTORY | O_CLOEXEC;
        // SAFETY: the string literal is readable and NUL terminated.
        // Linux ignores the invalid directory descriptor for an absolute path.
        let directory = unsafe { openat(-1, c"/".as_ptr(), flags, 0) }.unwrap();

        // SAFETY: the string literal is readable and NUL terminated.
        let result = unsafe { openat(directory, c".".as_ptr(), O_WRONLY, 0) };

        // SAFETY: this test owns the descriptor returned above.
        assert_eq!(unsafe { close(directory) }, Ok(()));
        assert_eq!(result, Err(Errno::EISDIR));
    }

    #[test]
    fn rejects_a_bad_directory_descriptor_for_a_relative_path() {
        // SAFETY: the string literal is readable and NUL terminated.
        let result = unsafe { openat(-1, c".".as_ptr(), O_RDONLY, 0) };
        assert_eq!(result, Err(Errno::EBADF));
    }
}
