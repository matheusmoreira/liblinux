use core::ffi::c_char;

use crate::Errno;
use crate::FileDescriptor as Fd;
use crate::definitions;

pub unsafe fn renameat2(
    old_directory: Fd,
    old_path: *const c_char,
    new_directory: Fd,
    new_path: *const c_char,
    flags: u32,
) -> Result<(), Errno> {
    // SAFETY: `__NR_renameat2` takes these five arguments. The caller
    // is responsible for any reads Linux performs through either path.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_renameat2,
            old_directory as usize,
            old_path as usize,
            new_directory as usize,
            new_path as usize,
            flags as usize
        )
    };
    Errno::from_system_call(result).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::{
        AT_FDCWD, AT_REMOVEDIR, O_CLOEXEC, O_DIRECTORY, O_NOFOLLOW, O_PATH, RENAME_NOREPLACE,
    };
    use crate::system_calls::{close, openat, unlinkat};
    use core::ffi::CStr;

    struct Directory<'a> {
        parent: Fd,
        name: &'a CStr,
        fd: Fd,
    }

    impl Drop for Directory<'_> {
        fn drop(&mut self) {
            // SAFETY: we own the open descriptor and the name outlives this guard.
            unsafe {
                if self.fd >= 0 {
                    let _ = close(self.fd);
                }
                let _ = unlinkat(self.parent, self.name.as_ptr(), AT_REMOVEDIR);
            }
        }
    }

    fn create_directory(parent: Fd, name: &CStr) -> Directory<'_> {
        // SAFETY: mkdirat takes a directory descriptor, a readable
        // NUL-terminated name and the mode of the new directory.
        let result = unsafe {
            crate::system_call!(
                definitions::__NR_mkdirat,
                parent as usize,
                name.as_ptr() as usize,
                0o700
            )
        };
        Errno::from_system_call(result).unwrap();

        // Remove the directory even if opening it fails.
        let mut directory = Directory {
            parent,
            name,
            fd: -1,
        };
        let flags = O_PATH | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC;
        // SAFETY: the same name is still readable and NUL terminated.
        directory.fd = unsafe { openat(parent, name.as_ptr(), flags, 0) }.unwrap();
        directory
    }

    #[test]
    fn moves_a_directory_between_parents() {
        // SAFETY: getpid takes no arguments.
        let mut pid = unsafe { crate::system_call!(definitions::__NR_getpid) };
        let mut name = *b"liblinux-renameat2-0000000000\0";
        for digit in name.iter_mut().rev().skip(1).take(10) {
            *digit += (pid % 10) as u8;
            pid /= 10;
        }
        let root = create_directory(AT_FDCWD, CStr::from_bytes_with_nul(&name).unwrap());
        let source = create_directory(root.fd, c"renameat2-source");
        let destination = create_directory(source.fd, c"renameat2-destination");
        let old = create_directory(source.fd, c"old");
        let _new = create_directory(destination.fd, c"new");

        // Drop the marker first. The descriptor for `old` still refers
        // to the moved directory if an assertion fails after the rename.
        let _marker = create_directory(old.fd, c"marker");

        // SAFETY: both string literals are readable and NUL terminated.
        let rename = |flags| unsafe {
            renameat2(
                root.fd,
                c"renameat2-source/old".as_ptr(),
                source.fd,
                c"renameat2-destination/new".as_ptr(),
                flags,
            )
        };

        // Check that even the highest bit of `flags` reaches Linux.
        assert_eq!(rename(1 << 31), Err(Errno::EINVAL));
        assert_eq!(rename(RENAME_NOREPLACE), Err(Errno::EEXIST));
        assert_eq!(rename(0), Ok(()));

        // SAFETY: both string literals are readable and NUL terminated.
        unsafe {
            assert_eq!(
                unlinkat(source.fd, c"old".as_ptr(), AT_REMOVEDIR),
                Err(Errno::ENOENT)
            );
            assert_eq!(
                unlinkat(destination.fd, c"new/marker".as_ptr(), AT_REMOVEDIR),
                Ok(())
            );
        }
    }
}
