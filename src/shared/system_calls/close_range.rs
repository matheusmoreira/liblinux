use crate::Errno;
use crate::definitions;

pub unsafe fn close_range(first: u32, last: u32, flags: u32) -> Result<(), Errno> {
    // SAFETY: `__NR_close_range` takes three scalar arguments.
    // The caller is responsible for the effects on the descriptor table.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_close_range,
            first as usize,
            last as usize,
            flags as usize
        )
    };
    Errno::from_system_call(result).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::{O_CLOEXEC, O_NONBLOCK};
    use crate::system_calls::{close, read};

    #[test]
    fn closes_the_write_end_of_a_pipe() {
        let mut descriptors = [-1; 2];
        // SAFETY: pipe2 writes two file descriptors into the array.
        let result = unsafe {
            crate::system_call!(
                definitions::__NR_pipe2,
                descriptors.as_mut_ptr() as usize,
                (O_CLOEXEC | O_NONBLOCK) as usize
            )
        };
        Errno::from_system_call(result).unwrap();
        let [reader, writer] = descriptors;

        // SAFETY: the range contains only the write end, which we own.
        let closed = unsafe { close_range(writer as u32, writer as u32, 0) };

        // An open writer would give us EAGAIN instead of end of file.
        let mut byte = 0;
        // SAFETY: the read end is open and the byte is writable.
        let received = unsafe { read(reader, &mut byte, 1) };

        // SAFETY: we still own the reader and, on error, the writer.
        unsafe {
            close(reader).unwrap();
            if closed.is_err() {
                close(writer).unwrap();
            }
        }
        assert_eq!(closed, Ok(()));
        assert_eq!(received, Ok(0));
    }

    #[test]
    fn rejects_a_reversed_range() {
        // SAFETY: both numbers exceed the largest possible descriptor.
        let result = unsafe { close_range(u32::MAX, u32::MAX - 1, 0) };
        assert_eq!(result, Err(Errno::EINVAL));
    }

    #[test]
    fn rejects_the_highest_flag_bit() {
        // SAFETY: u32::MAX cannot identify an open descriptor.
        let result = unsafe { close_range(u32::MAX, u32::MAX, 1 << 31) };
        assert_eq!(result, Err(Errno::EINVAL));
    }
}
