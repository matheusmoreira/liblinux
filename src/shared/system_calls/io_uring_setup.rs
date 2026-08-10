use crate::Errno;
use crate::definitions;
use crate::definitions::io_uring_params;

pub unsafe fn io_uring_setup(
    entries: u32,
    parameters: *mut io_uring_params,
) -> Result<usize, Errno> {
    // SAFETY: `__NR_io_uring_setup` is a 2 argument system call
    // with a scalar entry count and an input/output user space pointer.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_io_uring_setup,
            entries as usize,
            parameters as usize
        )
    };
    Errno::from_system_call(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FileDescriptor as Fd;
    use crate::definitions::{
        IORING_SETUP_REGISTERED_FD_ONLY, io_cqring_offsets, io_sqring_offsets,
    };
    use crate::system_calls::close;
    use core::mem::{align_of, offset_of, size_of};

    fn zeroed_parameters() -> io_uring_params {
        // SAFETY: All scalar fields and array elements in the structure
        // and its nested offsets are unsigned integers, valid at zero.
        unsafe { core::mem::zeroed() }
    }

    #[test]
    fn parameters_match_the_kernel_layout() {
        assert_eq!(size_of::<io_uring_params>(), 120);
        assert_eq!(align_of::<io_uring_params>(), 8);
        assert_eq!(offset_of!(io_uring_params, sq_entries), 0);
        assert_eq!(offset_of!(io_uring_params, cq_entries), 4);
        assert_eq!(offset_of!(io_uring_params, flags), 8);
        assert_eq!(offset_of!(io_uring_params, sq_thread_cpu), 12);
        assert_eq!(offset_of!(io_uring_params, sq_thread_idle), 16);
        assert_eq!(offset_of!(io_uring_params, features), 20);
        assert_eq!(offset_of!(io_uring_params, wq_fd), 24);
        assert_eq!(offset_of!(io_uring_params, resv), 28);
        assert_eq!(offset_of!(io_uring_params, sq_off), 40);
        assert_eq!(offset_of!(io_uring_params, cq_off), 80);

        assert_eq!(size_of::<io_sqring_offsets>(), 40);
        assert_eq!(align_of::<io_sqring_offsets>(), 8);
        assert_eq!(offset_of!(io_sqring_offsets, head), 0);
        assert_eq!(offset_of!(io_sqring_offsets, tail), 4);
        assert_eq!(offset_of!(io_sqring_offsets, ring_mask), 8);
        assert_eq!(offset_of!(io_sqring_offsets, ring_entries), 12);
        assert_eq!(offset_of!(io_sqring_offsets, flags), 16);
        assert_eq!(offset_of!(io_sqring_offsets, dropped), 20);
        assert_eq!(offset_of!(io_sqring_offsets, array), 24);
        assert_eq!(offset_of!(io_sqring_offsets, resv1), 28);
        assert_eq!(offset_of!(io_sqring_offsets, user_addr), 32);

        assert_eq!(size_of::<io_cqring_offsets>(), 40);
        assert_eq!(align_of::<io_cqring_offsets>(), 8);
        assert_eq!(offset_of!(io_cqring_offsets, head), 0);
        assert_eq!(offset_of!(io_cqring_offsets, tail), 4);
        assert_eq!(offset_of!(io_cqring_offsets, ring_mask), 8);
        assert_eq!(offset_of!(io_cqring_offsets, ring_entries), 12);
        assert_eq!(offset_of!(io_cqring_offsets, overflow), 16);
        assert_eq!(offset_of!(io_cqring_offsets, cqes), 20);
        assert_eq!(offset_of!(io_cqring_offsets, flags), 24);
        assert_eq!(offset_of!(io_cqring_offsets, resv1), 28);
        assert_eq!(offset_of!(io_cqring_offsets, user_addr), 32);
    }

    #[test]
    fn creates_a_ring_and_reports_the_rounded_queue_sizes() {
        let mut parameters = zeroed_parameters();

        // SAFETY: `parameters` is initialized and writable. With no flags,
        // Linux uses its own ring memory and returns a file descriptor.
        let result = unsafe { io_uring_setup(3, &mut parameters) }.unwrap();
        let descriptor = Fd::try_from(result).unwrap();

        // SAFETY: This test owns the newly created descriptor.
        assert_eq!(unsafe { close(descriptor) }, Ok(()));
        assert_eq!(parameters.sq_entries, 4);
        assert_eq!(parameters.cq_entries, 8);
    }

    #[test]
    fn rejects_zero_entries() {
        let mut parameters = zeroed_parameters();

        // SAFETY: `parameters` is initialized and writable.
        assert_eq!(
            unsafe { io_uring_setup(0, &mut parameters) },
            Err(Errno::EINVAL)
        );
    }

    #[test]
    fn reads_parameters_before_rejecting_zero_entries() {
        // SAFETY: The null pointer is deliberately inaccessible to Linux.
        assert_eq!(
            unsafe { io_uring_setup(0, core::ptr::null_mut()) },
            Err(Errno::EFAULT)
        );
    }

    #[test]
    fn registered_only_requires_caller_provided_ring_memory() {
        let mut parameters = zeroed_parameters();
        parameters.flags = IORING_SETUP_REGISTERED_FD_ONLY;

        // SAFETY: `parameters` is initialized and writable.
        // Without NO_MMAP, Linux never uses the embedded addresses.
        assert_eq!(
            unsafe { io_uring_setup(1, &mut parameters) },
            Err(Errno::EINVAL)
        );
    }
}
