use crate::Errno;
use crate::definitions;

pub unsafe fn io_uring_register(
    ring: u32,
    opcode: u32,
    argument: *mut u8,
    argument_count: u32,
) -> Result<usize, Errno> {
    // SAFETY: `__NR_io_uring_register` is a 4 argument system call
    // with three scalars and an opcode-dependent user space pointer.
    let result = unsafe {
        crate::system_call!(
            definitions::__NR_io_uring_register,
            ring as usize,
            opcode as usize,
            argument as usize,
            argument_count as usize
        )
    };
    Errno::from_system_call(result)
}

#[cfg(test)]
mod tests {
    use super::io_uring_register;
    use crate::definitions::*;
    use crate::system_calls::{close, epoll_create1, io_uring_setup};
    use crate::{Errno, FileDescriptor as Fd};
    use core::mem::{align_of, offset_of, size_of, zeroed};
    use core::ptr::from_mut;

    // Size, alignment and byte offsets from the Linux UAPI on both LP64 targets.
    macro_rules! layout {
        ($ty:ty, $size:literal, $align:literal, $($field:ident: $offset:literal),+ $(,)?) => {
            assert_eq!(size_of::<$ty>(), $size, stringify!($ty));
            assert_eq!(align_of::<$ty>(), $align, stringify!($ty));
            $(assert_eq!(offset_of!($ty, $field), $offset, stringify!($ty::$field));)+
        };
    }

    #[test]
    fn registration_objects_have_the_linux_uapi_layouts() {
        layout!(iovec, 16, 8, iov_base: 0, iov_len: 8);
        layout!(io_uring_files_update, 16, 8, offset: 0, resv: 4, fds: 8);
        layout!(io_uring_region_desc, 64, 8,
            user_addr: 0, size: 8, flags: 16, id: 20, mmap_offset: 24, __resv: 32,
        );
        layout!(io_uring_mem_region_reg, 32, 8, region_uptr: 0, flags: 8, __resv: 16);
        layout!(io_uring_rsrc_register, 32, 8, nr: 0, flags: 4, resv2: 8, data: 16, tags: 24);
        layout!(io_uring_rsrc_update, 16, 8, offset: 0, resv: 4, data: 8);
        layout!(io_uring_rsrc_update2, 32, 8,
            offset: 0, flags: 4, data: 8, tags: 16, nr: 24, resv2: 28,
        );
        layout!(io_uring_regbuf_desc, 80, 8,
            r#type: 0, flags: 4, size: 8, uaddr: 16, dmabuf_fd: 24, target_fd: 28, __resv: 32,
        );
        layout!(io_uring_probe_op, 8, 4, op: 0, resv: 1, flags: 2, resv2: 4);
        layout!(io_uring_probe, 16, 4, last_op: 0, ops_len: 1, resv: 2, resv2: 4);
        layout!(io_uring_restriction, 16, 4, opcode: 0, argument: 2, resv: 3, resv2: 4);
        layout!(io_uring_task_restriction, 16, 4, flags: 0, nr_res: 2, resv: 4);
        layout!(io_uring_clock_register, 16, 4, clockid: 0, __resv: 4);
        layout!(io_uring_clone_buffers, 32, 4,
            src_fd: 0, flags: 4, src_off: 8, dst_off: 12, nr: 16, pad: 20,
        );
        layout!(io_uring_buf, 16, 8, addr: 0, len: 8, bid: 12, resv: 14);
        layout!(io_uring_buf_ring, 16, 8, resv1: 0, resv2: 8, resv3: 12, tail: 14);
        layout!(io_uring_buf_reg, 40, 8,
            ring_addr: 0, ring_entries: 8, bgid: 12, flags: 14, min_left: 16, resv: 20,
        );
        layout!(io_uring_buf_status, 40, 4, buf_group: 0, head: 4, resv: 8);
        layout!(io_uring_napi, 16, 4,
            busy_poll_to: 0, prefer_busy_poll: 4, opcode: 5, pad: 6, op_param: 8, resv: 12,
        );
        layout!(io_uring_sync_cancel_reg, 64, 8,
            addr: 0, fd: 8, flags: 12, timeout: 16, opcode: 32, pad: 33, pad2: 40,
        );
        layout!(io_uring_file_index_range, 16, 8, off: 0, len: 4, resv: 8);
    }

    #[test]
    fn query_objects_have_the_linux_uapi_layouts() {
        layout!(io_uring_query_hdr, 40, 8,
            next_entry: 0, query_data: 8, query_op: 16, size: 20, result: 24, __resv: 28,
        );
        layout!(io_uring_query_opcode, 48, 8,
            nr_request_opcodes: 0, nr_register_opcodes: 4, feature_flags: 8,
            ring_setup_flags: 16, enter_flags: 24, sqe_flags: 32, nr_query_opcodes: 40,
            __pad: 44,
        );
        layout!(io_uring_query_zcrx, 40, 8,
            register_flags: 0, area_flags: 8, nr_ctrl_opcodes: 16, features: 20,
            rq_hdr_size: 24, rq_hdr_alignment: 28, __resv2: 32,
        );
        layout!(io_uring_query_scq, 16, 8, hdr_size: 0, hdr_alignment: 8);
        layout!(io_uring_query_zcrx_event, 48, 8,
            event_flags: 0, stats_size: 4, stats_off_alignment: 8, __resv1: 12, __resv2: 16,
        );
    }

    #[test]
    fn receive_objects_have_the_linux_uapi_layouts() {
        layout!(io_uring_zcrx_rqe, 16, 8, off: 0, len: 8, __pad: 12);
        layout!(io_uring_zcrx_cqe, 16, 8, off: 0, __pad: 8);
        layout!(io_uring_zcrx_offsets, 32, 8, head: 0, tail: 4, rqes: 8, __resv2: 12, __resv: 16);
        layout!(io_uring_zcrx_area_reg, 48, 8,
            addr: 0, len: 8, rq_area_token: 16, flags: 24, dmabuf_fd: 28, __resv2: 32,
        );
        layout!(io_uring_zcrx_ifq_reg, 96, 8,
            if_idx: 0, if_rxq: 4, rq_entries: 8, flags: 12, area_ptr: 16, region_ptr: 24,
            offsets: 32, zcrx_id: 64, rx_buf_len: 68, event_desc: 72, __resv: 80,
        );
        layout!(zcrx_stats, 16, 8, copy_count: 0, copy_bytes: 8);
        layout!(zcrx_event_desc, 96, 8,
            user_data: 0, type_mask: 8, flags: 12, stats_offset: 16, __resv2: 24,
        );
        layout!(zcrx_ctrl_flush_rq, 48, 8, __resv: 0);
        layout!(zcrx_ctrl_export, 48, 4, zcrx_fd: 0, __resv1: 4);
        layout!(zcrx_ctrl_arm_event, 48, 4, event_type: 0, __resv: 4);
        layout!(zcrx_ctrl_add_area, 48, 8, area_ptr: 0, __resv: 8);
        layout!(zcrx_ctrl_arg, 48, 8, zc_export: 0, zc_flush: 0, zc_arm_event: 0, zc_area: 0);
        layout!(zcrx_ctrl, 72, 8, zcrx_id: 0, op: 4, __resv: 8, arg: 24);
    }

    #[test]
    fn filter_objects_have_the_linux_uapi_layouts() {
        layout!(sock_filter, 8, 4, code: 0, jt: 2, jf: 3, k: 4);
        layout!(io_uring_bpf_filter, 64, 8,
            opcode: 0, flags: 4, filter_len: 8, pdu_size: 12, resv: 13, filter_ptr: 16,
            resv2: 24,
        );
        layout!(io_uring_bpf, 72, 8, cmd_type: 0, cmd_flags: 2, resv: 4, filter: 8);
        layout!(io_uring_bpf_socket, 12, 4, family: 0, r#type: 4, protocol: 8);
        layout!(io_uring_bpf_open, 24, 8, flags: 0, mode: 8, resolve: 16);
        layout!(io_uring_bpf_connect, 24, 4, family: 0, port: 4, pad: 6, addr: 8);
        layout!(io_uring_bpf_data, 24, 8, socket: 0, open: 0, connect: 0);
        layout!(io_uring_bpf_ctx, 40, 8,
            user_data: 0, opcode: 8, sqe_flags: 9, pdu_size: 10, pad: 11, data: 16,
        );
    }

    struct Descriptor(Fd);

    impl Drop for Descriptor {
        fn drop(&mut self) {
            // SAFETY: This test owns the descriptor until the guard is dropped.
            let _ = unsafe { close(self.0) };
        }
    }

    struct Ring {
        descriptor: Descriptor,
        features: u32,
    }

    impl Ring {
        fn new() -> Self {
            // SAFETY: All fields are integers or arrays of integers.
            let mut params: io_uring_params = unsafe { zeroed() };
            // SAFETY: Linux allocates the queues and returns an ordinary
            // descriptor. The initialized parameters are writable.
            let fd = unsafe { io_uring_setup(4, &mut params) }.unwrap();
            Self {
                descriptor: Descriptor(Fd::try_from(fd).unwrap()),
                features: params.features,
            }
        }

        fn fd(&self) -> u32 {
            self.descriptor.0 as u32
        }
    }

    #[repr(C)]
    struct Probe {
        header: io_uring_probe,
        ops: [io_uring_probe_op; 257],
    }

    impl Probe {
        fn new() -> Self {
            // SAFETY: The header and all entries contain only integers.
            unsafe { zeroed() }
        }

        fn read(&mut self, ring: u32, selector: u32, count: u32) -> Result<usize, Errno> {
            assert_eq!(selector & !IORING_REGISTER_USE_REGISTERED_RING, 0);
            assert!(count as usize <= self.ops.len());
            // SAFETY: The initialized header and array are contiguous,
            // and Linux has exclusive access to the requested entries.
            unsafe {
                io_uring_register(
                    ring,
                    selector | IORING_REGISTER_PROBE,
                    from_mut(self).cast(),
                    count,
                )
            }
        }
    }

    #[test]
    fn probes_only_the_requested_submission_operations() {
        assert_eq!(offset_of!(Probe, ops), size_of::<io_uring_probe>());
        let ring = Ring::new();
        let mut probe = Probe::new();
        probe.ops[1].op = 0xa5;
        assert_eq!(probe.read(ring.fd(), 0, 1), Ok(0));
        assert_eq!(probe.header.ops_len, 1);
        assert_eq!(probe.ops[0].op, IORING_OP_NOP);
        assert_ne!(probe.ops[0].flags & IO_URING_OP_SUPPORTED, 0);
        assert_eq!(probe.ops[1].op, 0xa5);

        // Truncating the count to eight bits would turn 257 into a
        // valid one-entry probe. Use a fresh, zeroed buffer for this call.
        assert_eq!(Probe::new().read(ring.fd(), 0, 257), Err(Errno::EINVAL));
    }

    struct RegisteredRing<'a> {
        owner: &'a Ring,
        slot: u32,
    }

    impl Drop for RegisteredRing<'_> {
        fn drop(&mut self) {
            if self.slot == u32::MAX {
                return;
            }
            let mut update = io_uring_rsrc_update {
                offset: self.slot,
                resv: 0,
                data: 0,
            };
            // SAFETY: This task owns the assigned slot. The initialized
            // record lives through the call, and the ring is still open.
            let _ = unsafe {
                io_uring_register(
                    self.owner.fd(),
                    IORING_UNREGISTER_RING_FDS,
                    from_mut(&mut update).cast(),
                    1,
                )
            };
        }
    }

    #[test]
    fn a_partial_ring_registration_writes_back_a_usable_slot() {
        let ring = Ring::new();
        if ring.features & IORING_FEAT_REG_REG_RING == 0 {
            return;
        }

        let request = |resv| io_uring_rsrc_update {
            offset: u32::MAX,
            resv,
            data: u64::from(ring.fd()),
        };
        let mut updates = [request(0), request(1)];
        // SAFETY: Both records are initialized and writable. Each data
        // field holds the value of a live descriptor. The second record
        // has a nonzero reserved word and cannot install a second slot.
        let count = unsafe {
            io_uring_register(
                ring.fd(),
                IORING_REGISTER_RING_FDS,
                updates.as_mut_ptr().cast(),
                2,
            )
        };
        let slot = updates[0].offset;
        let registered = RegisteredRing { owner: &ring, slot };
        assert_eq!(count, Ok(1));
        assert_ne!(slot, u32::MAX);
        assert_eq!(updates[1].offset, u32::MAX);

        let mut probe = Probe::new();
        let selector = IORING_REGISTER_USE_REGISTERED_RING;
        assert_eq!(probe.read(slot, selector, 1), Ok(0));
        assert_eq!(probe.header.ops_len, 1);
        drop(registered);
        assert_eq!(Probe::new().read(slot, selector, 1), Err(Errno::EBADF));
    }

    #[test]
    fn the_original_file_update_counts_descriptors() {
        let ring = Ring::new();
        let file = Descriptor(epoll_create1(EPOLL_CLOEXEC).unwrap());
        let mut files = [file.0, -1];
        // SAFETY: Linux reads both descriptors and acquires its own file
        // reference. The second slot starts out empty.
        let result = unsafe {
            io_uring_register(
                ring.fd(),
                IORING_REGISTER_FILES,
                files.as_mut_ptr().cast(),
                2,
            )
        };
        assert_eq!(result, Ok(0));

        let replacements = [-1i32, file.0];
        let mut update = io_uring_files_update {
            offset: 0,
            resv: 0,
            fds: replacements.as_ptr() as u64,
        };
        // SAFETY: There is one initialized header and exactly two
        // replacement descriptors. Closing the ring releases its table.
        let result = unsafe {
            io_uring_register(
                ring.fd(),
                IORING_REGISTER_FILES_UPDATE,
                from_mut(&mut update).cast(),
                2,
            )
        };
        assert_eq!(result, Ok(2));
    }
}
