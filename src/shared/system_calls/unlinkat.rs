use core::ffi::c_char;

use crate::Errno;
use crate::FileDescriptor as Fd;
use crate::definitions;

pub unsafe fn unlinkat(directory: Fd, path: *const c_char, flags: i32) -> Result<(), Errno> {
    // SAFETY: `__NR_unlinkat` takes these three arguments. The caller
    // is responsible for any reads Linux performs through `path`.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_unlinkat,
            directory as usize,
            path as usize,
            flags as usize
        )
    };
    Errno::from_system_call(result).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::{AT_FDCWD, AT_REMOVEDIR};

    #[test]
    fn distinguishes_file_and_directory_removal() {
        // Neither operation can remove `..`, but each returns a different error.
        let path = c"..".as_ptr();
        // SAFETY: the string literal is readable and NUL terminated.
        let file = unsafe { unlinkat(AT_FDCWD, path, 0) };
        // SAFETY: the same string literal is still valid.
        let directory = unsafe { unlinkat(AT_FDCWD, path, AT_REMOVEDIR) };

        assert_eq!(file, Err(Errno::EISDIR));
        assert_eq!(directory, Err(Errno::ENOTEMPTY));
    }

    #[test]
    fn rejects_a_bad_directory_descriptor_for_a_relative_path() {
        // SAFETY: the string literal is readable and NUL terminated.
        let result = unsafe { unlinkat(-1, c".".as_ptr(), 0) };
        assert_eq!(result, Err(Errno::EBADF));
    }
}
