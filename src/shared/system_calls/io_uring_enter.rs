use crate::Errno;
use crate::definitions;

pub unsafe fn io_uring_enter(
    ring: u32,
    to_submit: u32,
    minimum_complete: u32,
    flags: u32,
    argument: *const u8,
    argument_size: usize,
) -> Result<usize, Errno> {
    // SAFETY: `__NR_io_uring_enter` takes four unsigned integers,
    // a pointer or byte offset, and a size in bytes. The calling task
    // is responsible for the ring, its requests and the wait arguments.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_io_uring_enter,
            ring as usize,
            to_submit as usize,
            minimum_complete as usize,
            flags as usize,
            argument as usize,
            argument_size
        )
    };
    Errno::from_system_call(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FileDescriptor as Fd;
    use crate::definitions::{
        __kernel_timespec, IORING_ENTER_EXT_ARG, IORING_ENTER_GETEVENTS, IORING_FEAT_EXT_ARG,
        IORING_OFF_CQ_RING, IORING_OFF_SQ_RING, IORING_OFF_SQES, IORING_OP_NOP, MAP_SHARED,
        PROT_READ, PROT_WRITE, io_uring_cqe, io_uring_getevents_arg, io_uring_params,
        io_uring_reg_wait, io_uring_sqe,
    };
    use crate::system_calls::{close, io_uring_setup, mmap, munmap};
    use core::mem::{align_of, offset_of, size_of};
    use core::ptr::{from_ref, null, null_mut};
    use core::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn fixed_entries_have_the_native_uapi_layout() {
        assert_eq!(size_of::<io_uring_sqe>(), 64);
        assert_eq!(align_of::<io_uring_sqe>(), 8);
        assert_eq!(offset_of!(io_uring_sqe, opcode), 0);
        assert_eq!(offset_of!(io_uring_sqe, flags), 1);
        assert_eq!(offset_of!(io_uring_sqe, ioprio), 2);
        assert_eq!(offset_of!(io_uring_sqe, fd), 4);
        assert_eq!(offset_of!(io_uring_sqe, off), 8);
        assert_eq!(offset_of!(io_uring_sqe, addr), 16);
        assert_eq!(offset_of!(io_uring_sqe, len), 24);
        assert_eq!(offset_of!(io_uring_sqe, rw_flags), 28);
        assert_eq!(offset_of!(io_uring_sqe, user_data), 32);
        assert_eq!(offset_of!(io_uring_sqe, buf_index), 40);
        assert_eq!(offset_of!(io_uring_sqe, personality), 42);
        assert_eq!(offset_of!(io_uring_sqe, splice_fd_in), 44);
        assert_eq!(offset_of!(io_uring_sqe, addr3), 48);
        assert_eq!(offset_of!(io_uring_sqe, __pad2), 56);

        assert_eq!(size_of::<io_uring_cqe>(), 16);
        assert_eq!(align_of::<io_uring_cqe>(), 8);
        assert_eq!(offset_of!(io_uring_cqe, user_data), 0);
        assert_eq!(offset_of!(io_uring_cqe, res), 8);
        assert_eq!(offset_of!(io_uring_cqe, flags), 12);

        assert_eq!(size_of::<io_uring_getevents_arg>(), 24);
        assert_eq!(align_of::<io_uring_getevents_arg>(), 8);
        assert_eq!(offset_of!(io_uring_getevents_arg, sigmask), 0);
        assert_eq!(offset_of!(io_uring_getevents_arg, sigmask_sz), 8);
        assert_eq!(offset_of!(io_uring_getevents_arg, min_wait_usec), 12);
        assert_eq!(offset_of!(io_uring_getevents_arg, ts), 16);

        assert_eq!(size_of::<io_uring_reg_wait>(), 64);
        assert_eq!(align_of::<io_uring_reg_wait>(), 8);
        assert_eq!(offset_of!(io_uring_reg_wait, ts), 0);
        assert_eq!(offset_of!(io_uring_reg_wait, min_wait_usec), 16);
        assert_eq!(offset_of!(io_uring_reg_wait, flags), 20);
        assert_eq!(offset_of!(io_uring_reg_wait, sigmask), 24);
        assert_eq!(offset_of!(io_uring_reg_wait, sigmask_sz), 32);
        assert_eq!(offset_of!(io_uring_reg_wait, pad), 36);
        assert_eq!(offset_of!(io_uring_reg_wait, pad2), 48);
    }

    #[test]
    fn checks_flags_before_looking_up_the_ring() {
        // SAFETY: Neither call can reach a ring or access a wait argument.
        assert_eq!(
            unsafe { io_uring_enter(u32::MAX, 0, 0, 1 << 31, null(), 0) },
            Err(Errno::EINVAL)
        );
        assert_eq!(
            unsafe { io_uring_enter(u32::MAX, 0, 0, 0, null(), 0) },
            Err(Errno::EBADF)
        );
    }

    struct Ring {
        descriptor: Fd,
        parameters: io_uring_params,
    }

    impl Ring {
        fn new() -> Self {
            // SAFETY: All scalar fields and array elements are valid at zero.
            let mut parameters: io_uring_params = unsafe { core::mem::zeroed() };
            // SAFETY: `parameters` is initialized and writable. With flags
            // clear Linux allocates the queues and returns a file descriptor.
            let result = unsafe { io_uring_setup(4, &mut parameters) }.unwrap();
            Self {
                descriptor: Fd::try_from(result).unwrap(),
                parameters,
            }
        }
    }

    impl Drop for Ring {
        fn drop(&mut self) {
            // SAFETY: This ring owns the descriptor returned by io_uring_setup.
            let _ = unsafe { close(self.descriptor) };
        }
    }

    #[test]
    fn checks_the_extended_arguments_only_when_it_reaches_the_wait() {
        let ring = Ring::new();
        let flags = IORING_ENTER_GETEVENTS | IORING_ENTER_EXT_ARG;
        let timeout = __kernel_timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        let argument = io_uring_getevents_arg {
            sigmask: 0,
            sigmask_sz: 0,
            min_wait_usec: 0,
            ts: from_ref(&timeout) as u64,
        };
        let size = size_of::<io_uring_getevents_arg>();
        let enter = |to_submit, minimum_complete, arg: &io_uring_getevents_arg, size| {
            // SAFETY: The queues are empty. All inputs live through
            // the call. Linux checks the exact size before reading.
            unsafe {
                io_uring_enter(
                    ring.descriptor as u32,
                    to_submit,
                    minimum_complete,
                    flags,
                    from_ref(arg).cast(),
                    size,
                )
            }
        };

        if ring.parameters.features & IORING_FEAT_EXT_ARG == 0 {
            assert_eq!(enter(0, 0, &argument, size), Err(Errno::EINVAL));
            return;
        }

        assert_eq!(enter(0, 0, &argument, size), Ok(0));
        assert_eq!(enter(0, 1, &argument, size), Err(Errno::ETIME));
        assert_eq!(enter(0, 0, &argument, size - 1), Err(Errno::EINVAL));
        if let Some(high_bit) = 1usize.checked_shl(32) {
            assert_eq!(enter(0, 0, &argument, size + high_bit), Err(Errno::EINVAL));
        }

        // Asking for one submission when none are available skips
        // the wait altogether, even with the same invalid size.
        assert_eq!(enter(1, 0, &argument, size - 1), Ok(0));

        // Linux checks the nested mask size only if it needs to wait.
        let mask = 0u64;
        let bad_mask = io_uring_getevents_arg {
            sigmask: from_ref(&mask) as u64,
            sigmask_sz: 1,
            ..argument
        };
        assert_eq!(enter(0, 0, &bad_mask, size), Ok(0));
        assert_eq!(enter(0, 1, &bad_mask, size), Err(Errno::EINVAL));
    }

    struct Mapping {
        base: *mut u8,
        length: usize,
    }

    impl Mapping {
        fn new(ring: &Ring, offset: u64, length: usize) -> Self {
            // SAFETY: Linux chooses a fresh address for this mapping.
            // This test owns the ring and synchronizes all queue access.
            let base = unsafe {
                mmap(
                    null_mut(),
                    length,
                    PROT_READ | PROT_WRITE,
                    MAP_SHARED,
                    ring.descriptor,
                    offset as usize,
                )
            }
            .unwrap();
            Self { base, length }
        }
    }

    impl Drop for Mapping {
        fn drop(&mut self) {
            // SAFETY: All accesses to this mapping have finished.
            unsafe { munmap(self.base, self.length) }.unwrap();
        }
    }

    #[test]
    fn distinguishes_submission_counts_from_operation_results() {
        let ring = Ring::new();
        let p = &ring.parameters;
        assert_eq!(p.sq_entries, 4);
        assert!(p.cq_entries >= 3);
        let fd = ring.descriptor as u32;
        let sq = Mapping::new(
            &ring,
            IORING_OFF_SQ_RING,
            p.sq_off.array as usize + p.sq_entries as usize * size_of::<u32>(),
        );
        let cq = Mapping::new(
            &ring,
            IORING_OFF_CQ_RING,
            p.cq_off.cqes as usize + p.cq_entries as usize * size_of::<io_uring_cqe>(),
        );
        let sqes = Mapping::new(
            &ring,
            IORING_OFF_SQES,
            p.sq_entries as usize * size_of::<io_uring_sqe>(),
        );

        // SAFETY: Linux supplies aligned offsets into the corresponding
        // mappings. Only this test publishes SQEs and consumes CQEs.
        let (sq_head, sq_tail, cq_head, cq_tail) = unsafe {
            (
                AtomicU32::from_ptr(sq.base.add(p.sq_off.head as usize).cast()),
                AtomicU32::from_ptr(sq.base.add(p.sq_off.tail as usize).cast()),
                AtomicU32::from_ptr(cq.base.add(p.cq_off.head as usize).cast()),
                AtomicU32::from_ptr(cq.base.add(p.cq_off.tail as usize).cast()),
            )
        };

        let wait = if p.features & IORING_FEAT_EXT_ARG != 0 {
            IORING_ENTER_GETEVENTS | IORING_ENTER_EXT_ARG
        } else {
            0
        };
        // Publish one entry at a time. On rings supporting extended
        // waits the size below is deliberately wrong. A short submission
        // skips that check and a full submission masks the wait error.
        let submissions = [
            (IORING_OP_NOP, 1, wait, 0),
            (IORING_OP_NOP, 2, wait, 0),
            (u8::MAX, 1, 0, -i32::from(Errno::EINVAL.number())),
        ];
        for (slot, (opcode, to_submit, flags, expected)) in submissions.into_iter().enumerate() {
            let tag = 0x1234_5678_9000_0000 + slot as u64;
            let next = slot as u32 + 1;
            // SAFETY: The SQE has only integer fields. Each slot is
            // written once and published only after both writes finish.
            unsafe {
                let entry = io_uring_sqe {
                    opcode,
                    fd: -1,
                    user_data: tag,
                    ..core::mem::zeroed()
                };
                sqes.base.cast::<io_uring_sqe>().add(slot).write(entry);
                let array = sq.base.add(p.sq_off.array as usize).cast::<u32>();
                array.add(slot).write(slot as u32);
            }
            sq_tail.store(next, Ordering::Release);

            // SAFETY: Neither operation uses a buffer. The extended
            // argument size is rejected before any access to the pointer.
            assert_eq!(
                unsafe { io_uring_enter(fd, to_submit, 0, flags, null(), 0) },
                Ok(1)
            );
            assert_eq!(sq_head.load(Ordering::Acquire), next);
            assert_eq!(cq_tail.load(Ordering::Acquire), next);
            // SAFETY: Linux has published this CQE and cannot reuse
            // the slot until the release store to the completion head.
            let completion = unsafe {
                let entries = cq.base.add(p.cq_off.cqes as usize).cast::<io_uring_cqe>();
                entries.add(slot).read()
            };
            cq_head.store(next, Ordering::Release);
            assert_eq!(completion.user_data, tag);
            assert_eq!(completion.flags, 0);
            assert_eq!(completion.res, expected);
        }

        // SAFETY: The last array slot is ours. Its out-of-range index
        // makes Linux drop the entry without reading an SQE.
        let dropped = unsafe {
            let array = sq.base.add(p.sq_off.array as usize).cast::<u32>();
            array.add(3).write(p.sq_entries);
            AtomicU32::from_ptr(sq.base.add(p.sq_off.dropped as usize).cast())
        };
        sq_tail.store(4, Ordering::Release);
        // SAFETY: No other entries are pending and there is no wait.
        assert_eq!(unsafe { io_uring_enter(fd, 1, 0, 0, null(), 0) }, Ok(0));
        assert_eq!(sq_head.load(Ordering::Acquire), 4);
        assert_eq!(dropped.load(Ordering::Relaxed), 1);
        assert_eq!(cq_tail.load(Ordering::Acquire), 3);
    }
}
