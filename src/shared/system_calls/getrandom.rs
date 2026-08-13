use crate::Errno;
use crate::definitions;

pub unsafe fn getrandom(buffer: *mut u8, buffer_length: usize, flags: u32) -> Result<usize, Errno> {
    // SAFETY: `__NR_getrandom` takes an output buffer, its length
    // and flags. The caller is responsible for any writes Linux
    // performs through `buffer`.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_getrandom,
            buffer as usize,
            buffer_length,
            flags as usize
        )
    };
    Errno::from_system_call(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::GRND_INSECURE;

    #[test]
    fn returns_the_number_of_bytes_written() {
        // Use a length that does not fit in a byte.
        let mut buffer = [0u8; 257];

        // SAFETY: `buffer` remains writable during the system call.
        let result = unsafe { getrandom(buffer.as_mut_ptr(), buffer.len(), GRND_INSECURE) };
        assert_eq!(result, Ok(buffer.len()));
    }

    #[test]
    fn passes_the_highest_flag_bit() {
        let mut byte = 0;

        // SAFETY: `byte` is writable even if Linux accepts the flag.
        let result = unsafe { getrandom(&mut byte, 1, 1 << 31) };
        assert_eq!(result, Err(Errno::EINVAL));
    }

    #[test]
    fn passes_the_buffer_address() {
        let address = core::ptr::without_provenance_mut(usize::MAX);

        // SAFETY: the last address is outside writable user space.
        let result = unsafe { getrandom(address, 1, GRND_INSECURE) };
        assert_eq!(result, Err(Errno::EFAULT));
    }
}
