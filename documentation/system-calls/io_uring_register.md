Register or release io_uring resources,
configure a ring or query Linux's
supported operations.

`ring` is normally a file descriptor returned by
[`io_uring_setup`](crate::system_calls::io_uring_setup). With
[`IORING_REGISTER_USE_REGISTERED_RING`](crate::definitions::IORING_REGISTER_USE_REGISTERED_RING)
in `opcode`, it is an index into the calling task's table of
[registered rings](#registered-rings). Zero is valid in either case.

Set `ring` to `u32::MAX` to operate without a ring.
Linux recognizes this value even with the registered-ring bit set.
Only four operations accept it. You can [query Linux](#queries),
[send a message](#sending-a-message), or install
[restrictions](#restrictions) or [filters](#filters)
for the calling task.

The operation determines what `argument` points to
and how Linux interprets `argument_count`. For example,
[`IORING_REGISTER_FILES_UPDATE`](crate::definitions::IORING_REGISTER_FILES_UPDATE)
takes the number of file descriptors, while
[`IORING_REGISTER_FILES_UPDATE2`](crate::definitions::IORING_REGISTER_FILES_UPDATE2)
takes the size of the update structure in bytes.

Start with zeroed argument structures. Unless the operation
says otherwise, leave reserved fields and unused flags zero.

# Fixed files and buffers

A ring can have a table of files and a table of buffers.
Registering a file gives Linux a reference to the open file.
Closing the original descriptor leaves the registered file in place.
Registering a range of memory pins the pages that contain it.
Requests can then refer to these resources by their index in the table.

With [`IORING_REGISTER_FILES`](crate::definitions::IORING_REGISTER_FILES),
point `argument` at an array of signed 32-bit file descriptors.
Set `argument_count` to the number of entries. Use −1 to leave
a slot empty. A ring descriptor cannot itself be a fixed file.
The table can have up to 1,048,576 entries, subject to `RLIMIT_NOFILE`.

With [`IORING_REGISTER_BUFFERS`](crate::definitions::IORING_REGISTER_BUFFERS),
point `argument` at an array of [`iovec`](crate::definitions::iovec) structures.
Set `argument_count` to the number of buffers, up to 16,384. A null base and zero
length leave a slot empty. A nonempty range can cover up to 1 TiB. Pinning pages
can count against the caller's `RLIMIT_MEMLOCK` limit.

Both operations require at least one entry and a non-null array.
To remove a table, use [`IORING_UNREGISTER_FILES`](crate::definitions::IORING_UNREGISTER_FILES)
or [`IORING_UNREGISTER_BUFFERS`](crate::definitions::IORING_UNREGISTER_BUFFERS)
with a null `argument` and zero `argument_count`.

## Resource tags and sparse tables

For [`IORING_REGISTER_FILES2`](crate::definitions::IORING_REGISTER_FILES2)
and [`IORING_REGISTER_BUFFERS2`](crate::definitions::IORING_REGISTER_BUFFERS2),
point `argument` at an [`io_uring_rsrc_register`](crate::definitions::io_uring_rsrc_register).
Set `argument_count` to the size of this structure in bytes.
The number of slots goes in `nr`. Put the address of the descriptor
or vector array in `data`. To create an empty table of `nr` slots,
set [`IORING_RSRC_REGISTER_SPARSE`](crate::definitions::IORING_RSRC_REGISTER_SPARSE)
in `flags` and leave `data` zero.

`tags` is zero or the address of an array of `nr` 64-bit integers.
A zero tag requests no notification. Empty slots require zero tags.

If you replace or remove a resource while a request still uses it,
Linux keeps the old resource alive for that request. For a nonzero
tag Linux posts a completion when it releases the old registration.
The completion has the tag in `user_data` and zero in `res` and `flags`.
Use tags you can distinguish from request identifiers. Other registrations
of the same memory can still be in use.

## Updating slots

[`IORING_REGISTER_FILES_UPDATE`](crate::definitions::IORING_REGISTER_FILES_UPDATE)
takes an [`io_uring_rsrc_update`](crate::definitions::io_uring_rsrc_update).
Put the index of the first slot in `offset`, zero in `resv` and the address
of the array of replacement descriptors in `data`. Set `argument_count` to
the number of descriptors. The [`io_uring_files_update`](crate::definitions::io_uring_files_update)
has the same layout and calls the address field `fds`.

For [`IORING_REGISTER_FILES_UPDATE2`](crate::definitions::IORING_REGISTER_FILES_UPDATE2)
and [`IORING_REGISTER_BUFFERS_UPDATE`](crate::definitions::IORING_REGISTER_BUFFERS_UPDATE),
point `argument` at an [`io_uring_rsrc_update2`](crate::definitions::io_uring_rsrc_update2)
and set `argument_count` to its size in bytes. Put the first index
in `offset` and the number of entries in `nr`. The `data` and `tags`
fields describe the replacements starting at that index.

For files, set `flags` to zero. In either file update operation, −1 removes the file and
[`IORING_REGISTER_FILES_SKIP`](crate::definitions::IORING_REGISTER_FILES_SKIP)
leaves the slot alone. Neither accepts a nonzero replacement tag.

For buffers, `data` normally points to an array of [`iovec`](crate::definitions::iovec) entries.
If Linux reports [`IORING_FEAT_REGBUF_TYPES`](crate::definitions::IORING_FEAT_REGBUF_TYPES),
you can set [`IORING_RSRC_UPDATE_EXTENDED`](crate::definitions::IORING_RSRC_UPDATE_EXTENDED)
in `flags`. Linux then reads an array of
[`io_uring_regbuf_desc`](crate::definitions::io_uring_regbuf_desc)
structures. Each entry selects its own type.

 - [`IO_REGBUF_TYPE_EMPTY`](crate::definitions::IO_REGBUF_TYPE_EMPTY)
   clears the slot.
 - [`IO_REGBUF_TYPE_UADDR`](crate::definitions::IO_REGBUF_TYPE_UADDR)
   registers `size` bytes at `uaddr`.
 - [`IO_REGBUF_TYPE_DMABUF`](crate::definitions::IO_REGBUF_TYPE_DMABUF)
   registers the DMA buffer selected by `dmabuf_fd` for use with `target_fd`.
   Leave `size` and `uaddr` zero.
   The ring must have completion polling disabled.

Zero the descriptor flags, reserved words and fields unused by the type.

All three update operations require a nonempty range within the table.
Linux processes the entries in order and returns the number processed,
including skipped slots. If the first entry fails you get the error.
If a later entry fails you get a short count and the earlier changes stand.

## Allocating file slots

[`IORING_REGISTER_FILE_ALLOC_RANGE`](crate::definitions::IORING_REGISTER_FILE_ALLOC_RANGE)
limits which slots Linux may choose when a request asks for
[`IORING_FILE_INDEX_ALLOC`](crate::definitions::IORING_FILE_INDEX_ALLOC).
Point `argument` at an
[`io_uring_file_index_range`](crate::definitions::io_uring_file_index_range)
and set `argument_count` to zero. The range begins at `off`
and covers `len` slots. Its end must fit in the file table.

## Cloning buffers

[`IORING_REGISTER_CLONE_BUFFERS`](crate::definitions::IORING_REGISTER_CLONE_BUFFERS)
takes one [`io_uring_clone_buffers`](crate::definitions::io_uring_clone_buffers).
Set `argument_count` to one. The destination is `ring`. `src_fd` selects the source
ring, independently of how you selected the destination. Set
[`IORING_REGISTER_SRC_REGISTERED`](crate::definitions::IORING_REGISTER_SRC_REGISTERED)
in the structure's `flags` to use a registered source index.

Linux shares the registered buffers between the rings.
Both rings must have been created in the same address space.
Linux must charge the pinned pages to the same user for both rings
or exempt both from this charge.

Set `src_off`, `dst_off` and `nr` to select a range.
To clone the entire table set all three to zero.
If the destination already has a buffer table, set
[`IORING_REGISTER_DST_REPLACE`](crate::definitions::IORING_REGISTER_DST_REPLACE)
to replace the selected slots. Removing one ring's
registration leaves the other ring's references intact.

# Registered rings

A task can keep references to up to 16 rings in a table of its own.
These indices belong to the calling task even when several tasks
share the same file descriptor table.

For [`IORING_REGISTER_RING_FDS`](crate::definitions::IORING_REGISTER_RING_FDS),
point `argument` at an array of
[`io_uring_rsrc_update`](crate::definitions::io_uring_rsrc_update)
structures. Set `argument_count` to the number of entries, from 1 to 16.
In each entry put the ring descriptor itself in `data` and zero in `resv`.
Set `offset` to the desired slot or `u32::MAX` to let Linux choose a free slot.
Linux writes the assigned index back to `offset`.

You can pass that index to this call with
[`IORING_REGISTER_USE_REGISTERED_RING`](crate::definitions::IORING_REGISTER_USE_REGISTERED_RING)
in `opcode` or to [`io_uring_enter`](crate::system_calls::io_uring_enter) with
[`IORING_ENTER_REGISTERED_RING`](crate::definitions::IORING_ENTER_REGISTERED_RING) in its flags.
Closing the original descriptor leaves the slot usable.

[`IORING_UNREGISTER_RING_FDS`](crate::definitions::IORING_UNREGISTER_RING_FDS)
takes the same array and count. Put the index to remove in `offset`
and zero in both other fields. An empty slot counts as processed.
If the calling task has no io_uring context, Linux returns zero
without reading the array after checking the count.

Both operations can return a short count. If Linux cannot write back an
assigned slot, it removes that slot. Earlier successful entries remain.

# Provided buffers

A provided-buffer ring lets Linux choose a buffer for a request
from a group you supply. The group has a 16-bit identifier.

For [`IORING_REGISTER_PBUF_RING`](crate::definitions::IORING_REGISTER_PBUF_RING),
point `argument` at an [`io_uring_buf_reg`](crate::definitions::io_uring_buf_reg)
and set `argument_count` to one. Put the group identifier in `bgid`.
`ring_entries` must be a power of two from 1 through 32,768.

Normally `ring_addr` is the page-aligned address of the ring.
Provide room for `ring_entries` consecutive [`io_uring_buf`](crate::definitions::io_uring_buf)
structures, rounded up to a whole number of pages.
With [`IOU_PBUF_RING_MMAP`](crate::definitions::IOU_PBUF_RING_MMAP), leave `ring_addr` zero.
Linux allocates the ring. Use [`mmap`](crate::system_calls::mmap) with a shared mapping
at [`IORING_OFF_PBUF_RING`](crate::definitions::IORING_OFF_PBUF_RING) combined by bitwise OR with
`bgid` shifted left by [`IORING_OFF_PBUF_SHIFT`](crate::definitions::IORING_OFF_PBUF_SHIFT) bits.
Choose a group identifier whose shifted bits do not overlap
[`IORING_OFF_MMAP_MASK`](crate::definitions::IORING_OFF_MMAP_MASK).
Linux uses those bits to select the kind of mapping.

The [`io_uring_buf_ring`](crate::definitions::io_uring_buf_ring)
header occupies the same bytes as
entry zero. Its `tail` occupies the last two bytes of that entry.
When filling slot zero, write `addr`, `len` and `bid` separately.
Writing the whole structure would also overwrite the live tail.

Fill each entry before publishing it with a release store to the
16-bit tail. Linux reads the tail with acquire ordering. Let the counter
wrap and use `ring_entries - 1` as a mask when indexing the array.
Coordinate producers and never publish more entries than there are
free slots.

[`IORING_REGISTER_PBUF_STATUS`](crate::definitions::IORING_REGISTER_PBUF_STATUS)
takes one [`io_uring_buf_status`](crate::definitions::io_uring_buf_status)
with `buf_group` set to the group
identifier. Set `argument_count` to one. Linux writes back the current
`head`. A free slot tells you that Linux has consumed the descriptor.
The request can still be using the memory it described.

With [`IOU_PBUF_RING_INC`](crate::definitions::IOU_PBUF_RING_INC),
Linux can use the same buffer in
several completions. It advances `addr` and reduces `len` as it consumes
the buffer. `min_left` sets the minimum number of bytes worth keeping.
With zero, Linux keeps using the buffer as long as some space remains.
A nonzero setting requires incremental consumption. A completion with
[`IORING_CQE_F_BUF_MORE`](crate::definitions::IORING_CQE_F_BUF_MORE) means Linux
can keep using this buffer.

To remove the group, use
[`IORING_UNREGISTER_PBUF_RING`](crate::definitions::IORING_UNREGISTER_PBUF_RING)
with one [`io_uring_buf_reg`](crate::definitions::io_uring_buf_reg). Set `argument_count` to one.
Supply `bgid` and clear the flags and reserved fields.
Linux ignores `min_left` when removing the group.

# Queries

[`IORING_REGISTER_PROBE`](crate::definitions::IORING_REGISTER_PROBE)
tells you which submission operations the running kernel implements.
A ring's [restrictions](#restrictions) or [filters](#filters) can
still prevent you from using a supported operation.

Point `argument` at an [`io_uring_probe`](crate::definitions::io_uring_probe)
followed immediately by space for `argument_count` entries of type
[`io_uring_probe_op`](crate::definitions::io_uring_probe_op). You can request up to 256 entries.
Linux limits the number it accesses to the number of submission
opcodes it knows. Zero the header and entries before calling.

Linux returns zero and writes the highest known submission opcode
to `last_op` and the number of entries filled to `ops_len`.
With `argument_count` set to zero you get just the header.
Check each entry's `flags` for
[`IO_URING_OP_SUPPORTED`](crate::definitions::IO_URING_OP_SUPPORTED).

[`IORING_REGISTER_QUERY`](crate::definitions::IORING_REGISTER_QUERY) also works without a ring.
Set `argument_count` to zero. Point `argument` at the first
[`io_uring_query_hdr`](crate::definitions::io_uring_query_hdr)
or use a null pointer for an empty list.
Link the headers through `next_entry` and end the list with zero.

In each header put the address of a readable and writable object
in `query_data` and its capacity in bytes in `size`. Initialize the
object and clear `result` and the reserved fields. `query_op` selects
what Linux writes there.

 - [`IO_URING_QUERY_OPCODES`](crate::definitions::IO_URING_QUERY_OPCODES) fills an
   [`io_uring_query_opcode`](crate::definitions::io_uring_query_opcode)
   with opcode counts and supported flag masks.
 - [`IO_URING_QUERY_SCQ`](crate::definitions::IO_URING_QUERY_SCQ) fills an
   [`io_uring_query_scq`](crate::definitions::io_uring_query_scq)
   with the size and alignment of the shared queue header.
 - [`IO_URING_QUERY_ZCRX`](crate::definitions::IO_URING_QUERY_ZCRX) fills an
   [`io_uring_query_zcrx`](crate::definitions::io_uring_query_zcrx)
   with receive queue capabilities and refill queue requirements.
 - [`IO_URING_QUERY_ZCRX_EVENT`](crate::definitions::IO_URING_QUERY_ZCRX_EVENT) fills an
   [`io_uring_query_zcrx_event`](crate::definitions::io_uring_query_zcrx_event)
   with supported events and space requirements for counters.

Read each header's `result` even when the system call returns zero.
Linux can report a negative error number in one header and go on
to the next. For instance, an unknown query gives [`-EOPNOTSUPP`](crate::Errno::EOPNOTSUPP)
in `result` and zero in `size`. On success `size` tells you how many
bytes of the answer fit in the supplied space. Linux can clear
the unused part of that space.

# Credentials and access to the ring

## Personalities

[`IORING_REGISTER_PERSONALITY`](crate::definitions::IORING_REGISTER_PERSONALITY)
records the calling task's credentials in the ring. Pass a null `argument` and zero
`argument_count`. Linux returns the identifier you can put in
[`io_uring_sqe::personality`](crate::definitions::io_uring_sqe::personality).

To remove the registration use
[`IORING_UNREGISTER_PERSONALITY`](crate::definitions::IORING_UNREGISTER_PERSONALITY).
Pass a null `argument` and put the identifier in `argument_count`.
Requests that already acquired the credentials keep them.

## Restrictions

Create a ring with [`IORING_SETUP_R_DISABLED`](crate::definitions::IORING_SETUP_R_DISABLED)
to restrict its use before enabling it.
With [`IORING_REGISTER_RESTRICTIONS`](crate::definitions::IORING_REGISTER_RESTRICTIONS),
point `argument` at an array of
[`io_uring_restriction`](crate::definitions::io_uring_restriction) structures.
Set `argument_count` to the number of entries. Each entry's `opcode` determines
the meaning of its `argument` byte.

 - [`IORING_RESTRICTION_REGISTER_OP`](crate::definitions::IORING_RESTRICTION_REGISTER_OP)
   allows one registration opcode.
 - [`IORING_RESTRICTION_SQE_OP`](crate::definitions::IORING_RESTRICTION_SQE_OP)
   allows one submission opcode.
 - [`IORING_RESTRICTION_SQE_FLAGS_ALLOWED`](crate::definitions::IORING_RESTRICTION_SQE_FLAGS_ALLOWED)
   sets the mask of optional submission flags.
 - [`IORING_RESTRICTION_SQE_FLAGS_REQUIRED`](crate::definitions::IORING_RESTRICTION_SQE_FLAGS_REQUIRED)
   sets the mask of flags every submission must have.

Listing any registration opcodes excludes all others.
Specifying any submission restriction requires each submission's
opcode to be listed. All required flags must be present and
no bits outside the allowed and required masks may be set.
Repeated opcode entries add to a set. Repeated masks replace the
previous value. With a non-null pointer and zero entries Linux
denies all registration and submission operations once the ring is enabled.

You can install the restrictions only once. To enable the ring use
[`IORING_REGISTER_ENABLE_RINGS`](crate::definitions::IORING_REGISTER_ENABLE_RINGS)
with a null `argument` and zero `argument_count`. This puts the ring's own restrictions
into effect. With
[`IORING_SETUP_SINGLE_ISSUER`](crate::definitions::IORING_SETUP_SINGLE_ISSUER),
the task that enables the ring becomes its designated submitter.

To restrict the calling task, set `ring` to `u32::MAX`.
Point `argument` at an
[`io_uring_task_restriction`](crate::definitions::io_uring_task_restriction)
followed immediately by `nr_res` restriction entries.
Set `argument_count` to one. Linux checks that the header's
flags and reserved fields are zero. It currently ignores the
reserved fields in the individual entries.

Task restrictions apply to calls made without a ring.
New rings inherit them, as do child tasks. Existing rings keep their
own restrictions. Inherited registration restrictions can already
apply to a disabled ring. Allow the operations needed to configure
and enable it.

Installing task restrictions or a task filter requires
`no_new_privs` or `CAP_SYS_ADMIN` in the caller's user namespace.
Install task restrictions before task filters. Once the task has
either, Linux rejects a new task restriction list.

## Filters

With [`IORING_REGISTER_BPF_FILTER`](crate::definitions::IORING_REGISTER_BPF_FILTER),
point `argument` at an
[`io_uring_bpf`](crate::definitions::io_uring_bpf)
and set `argument_count` to one. Use an ordinary
or registered ring for a ring filter, or `u32::MAX`
for a task filter.

Set `cmd_type` to [`IO_URING_BPF_CMD_FILTER`](crate::definitions::IO_URING_BPF_CMD_FILTER).
In the [`io_uring_bpf_filter`](crate::definitions::io_uring_bpf_filter),
select the submission `opcode` and supply the address of `filter_len`
classic BPF instructions of type [`sock_filter`](crate::definitions::sock_filter)
in `filter_ptr`. Linux copies the program. The filter can read aligned
32-bit words of [`io_uring_bpf_ctx`](crate::definitions::io_uring_bpf_ctx).
Returning zero denies the request. If several filters apply, each must allow it.

`pdu_size` specifies how many bytes of operation-specific data
the filter expects. Linux writes its own size back, even when it
rejects the supplied size. A smaller size is acceptable unless
[`IO_URING_BPF_FILTER_SZ_STRICT`](crate::definitions::IO_URING_BPF_FILTER_SZ_STRICT) is set.
With [`IO_URING_BPF_FILTER_DENY_REST`](crate::definitions::IO_URING_BPF_FILTER_DENY_REST)
Linux also denies opcodes that still have no filter.

# Notifications and messages

## Completion notifications

With [`IORING_REGISTER_EVENTFD`](crate::definitions::IORING_REGISTER_EVENTFD),
point `argument` at one signed 32-bit event descriptor and set `argument_count`
to one. Linux keeps a reference to the event source and signals it for completion
notifications. Several completions can share a notification. Use the completion
queue to determine which requests completed.

[`IORING_REGISTER_EVENTFD_ASYNC`](crate::definitions::IORING_REGISTER_EVENTFD_ASYNC)
takes the same arguments and limits notifications to those issued by an io-wq worker.
A ring can have only one event descriptor registered at a time. To remove it use
[`IORING_UNREGISTER_EVENTFD`](crate::definitions::IORING_UNREGISTER_EVENTFD)
with a null `argument` and zero `argument_count`.

## Sending a message

[`IORING_REGISTER_SEND_MSG_RING`](crate::definitions::IORING_REGISTER_SEND_MSG_RING)
sends a message without a local ring. Set `ring` to `u32::MAX` and `argument_count`
to one. Point `argument` at a zeroed [`io_uring_sqe`](crate::definitions::io_uring_sqe)
filled in as follows.

 - Set `opcode` in the SQE to [`IORING_OP_MSG_RING`](crate::definitions::IORING_OP_MSG_RING)
   and `addr` to [`IORING_MSG_DATA`](crate::definitions::IORING_MSG_DATA).
 - Put the destination ring's file descriptor in `fd`.
 - Put the destination completion's `user_data` in `off`
   and its `res` in `len`.
 - To supply completion flags, set
   [`IORING_MSG_RING_FLAGS_PASS`](crate::definitions::IORING_MSG_RING_FLAGS_PASS)
   in `rw_flags` and put the flag bits in `splice_fd_in`.

Leave the SQE's `flags` zero. Only data messages are accepted here.
Linux checks the registration opcode against the calling task's
restrictions and the SQE against its submission restrictions and filters.
The destination ring must be enabled. Linux can arrange for the
destination task to post the completion after this call returns.

# Workers and polling

## Worker affinity and limits

[`IORING_REGISTER_IOWQ_AFF`](crate::definitions::IORING_REGISTER_IOWQ_AFF)
takes a non-null CPU mask. Set `argument_count` to its size in bytes,
greater than zero. Linux clears bits beyond a short mask and ignores bytes
beyond its own mask size. Use
[`IORING_UNREGISTER_IOWQ_AFF`](crate::definitions::IORING_UNREGISTER_IOWQ_AFF)
with a null `argument` and zero `argument_count` to clear the setting.

For [`IORING_REGISTER_IOWQ_MAX_WORKERS`](crate::definitions::IORING_REGISTER_IOWQ_MAX_WORKERS),
point `argument` at two writable `u32` values and set `argument_count` to two.
[`IO_WQ_BOUND`](crate::definitions::IO_WQ_BOUND) and
[`IO_WQ_UNBOUND`](crate::definitions::IO_WQ_UNBOUND) index the limits for
bounded and unbounded work. A zero leaves that limit alone.
To query both limits, supply two zeros. Linux writes the previous
limits back to the same array, or zeros if there is no worker pool.
A limit must fit in a signed 32-bit integer. Linux can cap it at
`RLIMIT_NPROC`.

With submission polling, Linux operates on the polling task's workers.
Otherwise it uses the calling task's workers and can propagate limits
to other workers associated with the ring. Linux changes the limits
before it copies the previous values back. If that copy fails,
Linux can return [`-EFAULT`](crate::Errno::EFAULT)
and leave the new limits installed.

## Network busy polling

[`IORING_REGISTER_NAPI`](crate::definitions::IORING_REGISTER_NAPI)
takes one readable and writable
[`io_uring_napi`](crate::definitions::io_uring_napi). Set `argument_count` to one.
With [`IO_URING_NAPI_REGISTER_OP`](crate::definitions::IO_URING_NAPI_REGISTER_OP) in `opcode`,
set `busy_poll_to` to the duration in microseconds, capped at 10,000,
and `prefer_busy_poll` to a nonzero value to prefer busy polling.
Set `op_param` to
[`IO_URING_NAPI_TRACKING_DYNAMIC`](crate::definitions::IO_URING_NAPI_TRACKING_DYNAMIC)
to discover NAPI identifiers or
[`IO_URING_NAPI_TRACKING_STATIC`](crate::definitions::IO_URING_NAPI_TRACKING_STATIC)
to supply them yourself.

In static mode use
[`IO_URING_NAPI_STATIC_ADD_ID`](crate::definitions::IO_URING_NAPI_STATIC_ADD_ID)
or [`IO_URING_NAPI_STATIC_DEL_ID`](crate::definitions::IO_URING_NAPI_STATIC_DEL_ID)
with the identifier in `op_param`.
Linux writes back the previous settings before checking the NAPI
opcode. Even an unknown opcode can therefore change the record.
This registration is incompatible with
[`IORING_SETUP_IOPOLL`](crate::definitions::IORING_SETUP_IOPOLL).

[`IORING_UNREGISTER_NAPI`](crate::definitions::IORING_UNREGISTER_NAPI)
takes `argument_count` equal to one.
Pass a null `argument` or point it at an [`io_uring_napi`](crate::definitions::io_uring_napi)
to receive the previous timeout and preference.

# Waiting and cancellation

## Clock

[`IORING_REGISTER_CLOCK`](crate::definitions::IORING_REGISTER_CLOCK)
selects the clock used for ring timeouts.
Point `argument` at an [`io_uring_clock_register`](crate::definitions::io_uring_clock_register)
and set `argument_count` to zero.
Put [`CLOCK_MONOTONIC`](crate::definitions::CLOCK_MONOTONIC) or
[`CLOCK_BOOTTIME`](crate::definitions::CLOCK_BOOTTIME) in `clockid`.
The latter includes time spent suspended.

## Parameter region

[`IORING_REGISTER_MEM_REGION`](crate::definitions::IORING_REGISTER_MEM_REGION)
registers one memory region with the ring. Set `argument_count` to one.
Point `argument` at an
[`io_uring_mem_region_reg`](crate::definitions::io_uring_mem_region_reg)
with the address of a readable and writable
[`io_uring_region_desc`](crate::definitions::io_uring_region_desc) in `region_uptr`.

Set `size` to a nonzero multiple of the page size.
Leave `id`, `mmap_offset` and the reserved fields zero.
Choose who supplies the memory in the region descriptor's `flags`.

 - With [`IORING_MEM_REGION_TYPE_USER`](crate::definitions::IORING_MEM_REGION_TYPE_USER),
   put a page-aligned address in `user_addr`. Linux pins the pages.
 - With zero flags, leave `user_addr` zero. Linux allocates the
   pages and writes the offset for [`mmap`](crate::system_calls::mmap) to `mmap_offset`.

To use the region for [wait arguments](crate::system_calls::io_uring_enter#wait-arguments),
set [`IORING_MEM_REGION_REG_WAIT_ARG`](crate::definitions::IORING_MEM_REGION_REG_WAIT_ARG)
in the registration's `flags` while the ring is disabled.
After enabling the ring you can select an
[`io_uring_reg_wait`](crate::definitions::io_uring_reg_wait)
by its byte offset in this region.

## Synchronous cancellation

[`IORING_REGISTER_SYNC_CANCEL`](crate::definitions::IORING_REGISTER_SYNC_CANCEL) takes one
[`io_uring_sync_cancel_reg`](crate::definitions::io_uring_sync_cancel_reg).
Set `argument_count` to one.
With zero `flags`, Linux looks for one request whose `user_data`
matches `addr`.

 - [`IORING_ASYNC_CANCEL_FD`](crate::definitions::IORING_ASYNC_CANCEL_FD)
   matches the file selected by `fd`.
   Add [`IORING_ASYNC_CANCEL_FD_FIXED`](crate::definitions::IORING_ASYNC_CANCEL_FD_FIXED)
   for a fixed-file index.
 - [`IORING_ASYNC_CANCEL_OP`](crate::definitions::IORING_ASYNC_CANCEL_OP)
   matches the submission `opcode`.
 - [`IORING_ASYNC_CANCEL_USERDATA`](crate::definitions::IORING_ASYNC_CANCEL_USERDATA)
   also tests `addr` when matching by file or opcode.
 - [`IORING_ASYNC_CANCEL_ALL`](crate::definitions::IORING_ASYNC_CANCEL_ALL)
   asks Linux to cancel all matches.
 - [`IORING_ASYNC_CANCEL_ANY`](crate::definitions::IORING_ASYNC_CANCEL_ANY)
   ignores the matching keys and selects all requests on this ring.

A single cancellation normally returns zero or [`-ENOENT`](crate::Errno::ENOENT)
if nothing matched. Cancelling multiple requests can return a count, including zero.

If a matching request is already running, Linux can wait for it
and try again. `timeout` is relative. Set both `tv_sec` and `tv_nsec`
to −1 to allow an indefinite wait. A wait can end with [`-ETIME`](crate::Errno::ETIME)
or [`-EINTR`](crate::Errno::EINTR).

Before reusing memory, make sure the original request has finished
using it. A completion marked with [`IORING_CQE_F_MORE`](crate::definitions::IORING_CQE_F_MORE)
means more completions can follow. With
[`IOSQE_CQE_SKIP_SUCCESS`](crate::definitions::IOSQE_CQE_SKIP_SUCCESS),
a successful request can omit its completion altogether.

# Resizing the queues

[`IORING_REGISTER_RESIZE_RINGS`](crate::definitions::IORING_REGISTER_RESIZE_RINGS)
requires a ring created with
[`IORING_SETUP_DEFER_TASKRUN`](crate::definitions::IORING_SETUP_DEFER_TASKRUN).
Point `argument` at an [`io_uring_params`](crate::definitions::io_uring_params)
and set `argument_count`
to one. Request the submission queue size in `sq_entries`.
You can set [`IORING_SETUP_CQSIZE`](crate::definitions::IORING_SETUP_CQSIZE)
to request `cq_entries`
and [`IORING_SETUP_CLAMP`](crate::definitions::IORING_SETUP_CLAMP) to limit oversized requests.
Linux preserves the ring's entry formats and memory allocation mode.

Stop other users from accessing the queues during the resize.
With [`IORING_SETUP_NO_MMAP`](crate::definitions::IORING_SETUP_NO_MMAP),
supply new storage in `sq_off.user_addr` and `cq_off.user_addr` as described in
[ring memory](crate::system_calls::io_uring_setup#ring-memory).
Keep the old storage available while Linux copies pending entries.

Linux writes back the new sizes and offsets before it finishes moving
the entries. If the entries cannot fit, Linux can return [`-EOVERFLOW`](crate::Errno::EOVERFLOW)
and keep using the old queues. On success use the new layout.
For kernel-allocated queues, map the new queues and unmap the old
queues before resuming access.

# Zero-copy receive

## Registering a receive queue

[`IORING_REGISTER_ZCRX_IFQ`](crate::definitions::IORING_REGISTER_ZCRX_IFQ)
takes one readable and writable
[`io_uring_zcrx_ifq_reg`](crate::definitions::io_uring_zcrx_ifq_reg).
Set `argument_count` to one.
Linux requires `CAP_NET_ADMIN`,
[`IORING_SETUP_DEFER_TASKRUN`](crate::definitions::IORING_SETUP_DEFER_TASKRUN)
and either [`IORING_SETUP_CQE32`](crate::definitions::IORING_SETUP_CQE32) or
[`IORING_SETUP_CQE_MIXED`](crate::definitions::IORING_SETUP_CQE_MIXED).

Put the interface index in `if_idx` and the receive queue index in
`if_rxq`. With [`ZCRX_REG_NODEV`](crate::definitions::ZCRX_REG_NODEV), leave both zero.
Linux then copies the data without attaching the queue to a device.

 - Set `rq_entries` to the desired number of refill entries. It must
   be nonzero. Linux rounds up to a power of two. It rejects values
   above 32,768 unless the ring was created with
   [`IORING_SETUP_CLAMP`](crate::definitions::IORING_SETUP_CLAMP),
   in which case it limits the count to 32,768.
 - Set `rx_buf_len` to zero for the default or to a supported power of
   two at least as large as a page. With `ZCRX_REG_NODEV`, only zero
   or the page size is accepted.
 - Put the address of an [`io_uring_zcrx_area_reg`](crate::definitions::io_uring_zcrx_area_reg)
   in `area_ptr`. Set `len` to a nonzero multiple of the page size,
   at most 1 TiB. Leave `rq_area_token` zero.
   For user memory, put the page-aligned address in `addr`.
   For a DMA buffer, set
   [`IORING_ZCRX_AREA_DMABUF`](crate::definitions::IORING_ZCRX_AREA_DMABUF)
   and supply `dmabuf_fd` with `addr` zero. The queue must be attached
   to a device and `len` must equal the full size of the DMA mapping.
 - Put the address of an [`io_uring_region_desc`](crate::definitions::io_uring_region_desc)
   in `region_ptr`.
   Use the same memory options as for a [parameter region](#parameter-region).
   Allow room for the refill header, the
   [`io_uring_zcrx_rqe`](crate::definitions::io_uring_zcrx_rqe)
   array and any optional statistics.
 - To request event notifications, put the address of a
   [`zcrx_event_desc`](crate::definitions::zcrx_event_desc)
   in `event_desc`. Set bit `n` in `type_mask`
   for event number `n`. Linux puts the event number in the completion's
   `res` and the supplied identifier in `user_data`. With
   [`ZCRX_EVENT_DESC_FLAG_STATS`](crate::definitions::ZCRX_EVENT_DESC_FLAG_STATS),
   reserve aligned space for
   [`zcrx_stats`](crate::definitions::zcrx_stats) after the entries and specify its byte offset
   from the start of the region in `stats_offset`.

Leave `zcrx_id` zero on input. Linux writes back the queue identifier,
the actual queue and buffer sizes, the
[`io_uring_zcrx_offsets`](crate::definitions::io_uring_zcrx_offsets)
and the area token. For kernel-allocated refill memory use the
`mmap_offset` returned in the region descriptor.

The [`io_uring_zcrx_cqe`](crate::definitions::io_uring_zcrx_cqe)
following a receive completion gives an offset including the area token.
[`IORING_ZCRX_AREA_MASK`](crate::definitions::IORING_ZCRX_AREA_MASK)
selects the token bits. Once you are done with the buffer, return
its offset through the refill queue. Initialize the refill entry
before publishing the tail with a release store. Read the head with
acquire ordering before reusing slots.

## Controlling and sharing a receive queue

[`IORING_REGISTER_ZCRX_CTRL`](crate::definitions::IORING_REGISTER_ZCRX_CTRL) takes a
[`zcrx_ctrl`](crate::definitions::zcrx_ctrl) with `argument_count` set to zero.
Set `zcrx_id` to the queue identifier and select the corresponding member of
[`arg`](crate::definitions::zcrx_ctrl_arg) with `op`.

 - [`ZCRX_CTRL_FLUSH_RQ`](crate::definitions::ZCRX_CTRL_FLUSH_RQ)
   processes pending refill entries.
   This can be necessary when there is no device to consume them.
 - [`ZCRX_CTRL_EXPORT`](crate::definitions::ZCRX_CTRL_EXPORT)
   creates a close-on-exec file descriptor.
   Zero `zc_export` on input. Linux returns the descriptor in
   `zc_export.zcrx_fd`. Close it with [`close`](crate::system_calls::close) when done.
 - [`ZCRX_CTRL_ARM_EVENT`](crate::definitions::ZCRX_CTRL_ARM_EVENT)
   rearms a notification that has fired.
   Put the event number in `zc_arm_event.event_type`, either
   [`ZCRX_EVENT_ALLOC_FAIL`](crate::definitions::ZCRX_EVENT_ALLOC_FAIL)
   or [`ZCRX_EVENT_COPY`](crate::definitions::ZCRX_EVENT_COPY).
 - [`ZCRX_CTRL_ADD_AREA`](crate::definitions::ZCRX_CTRL_ADD_AREA) takes the address of another
   [`io_uring_zcrx_area_reg`](crate::definitions::io_uring_zcrx_area_reg) in `zc_area.area_ptr`.
   The same requirements apply as for the [first area](#registering-a-receive-queue).
   Linux can write back the area token before registration fails.

To import an exported queue, use
[`IORING_REGISTER_ZCRX_IFQ`](crate::definitions::IORING_REGISTER_ZCRX_IFQ)
with [`ZCRX_REG_IMPORT`](crate::definitions::ZCRX_REG_IMPORT)
in `flags` and the descriptor in `if_idx`. Leave the queue index,
entry count and embedded pointers zero. Linux takes its own reference
and returns a queue identifier and refill offsets for the importing ring.

# Result and side effects

Unless specified above, a successful operation returns zero.
A positive result can be an identifier or a count.
Check for short counts before proceeding with another update.
Closing a descriptor only drops that reference. A registered slot,
an imported queue or an outstanding request can keep a resource alive.

Linux can write output or change state even when it returns an error.
For instance, a fault in a later query leaves earlier results in place.
An error copying out the worker limits can leave the new limits in effect.

## Ordering

Linux first removes the registered-ring bit from `opcode`.
It rejects an unknown operation before looking up `ring`
or accessing `argument`. It then checks for `u32::MAX` before
looking up a registered slot or an ordinary descriptor.

For a ring operation Linux takes the ring lock and checks the
designated submitter and applicable registration restrictions
before checking the operation's arguments. Some operations drop
the lock while waiting or coordinating with another ring or task.
For a call without a ring Linux checks the calling task's restrictions
before dispatching the operation.

# Errors

 - [`-EINVAL`](crate::Errno::EINVAL)

   The operation is unknown, unavailable for the selected kind of
   `ring` or incompatible with the ring's setup. A registered index
   is out of range or the task has no io_uring context for the lookup.

   Linux also checks operation-specific counts, sizes, flags, padding
   and ranges. For instance, it rejects a nonzero byte in the part of a
   probe it reads and a null array of restriction entries.

 - [`-EBADF`](crate::Errno::EBADF)

   A descriptor is invalid, a registered ring slot is empty,
   or a fixed-file registration attempted to install a ring.

 - [`-EOPNOTSUPP`](crate::Errno::EOPNOTSUPP)

   The selected descriptor refers to another kind of file.
   An operation can also require support missing from the kernel
   or device.

 - [`-EBADFD`](crate::Errno::EBADFD)

   The ring is already enabled when installing ring restrictions
   or enabling it. A message destination is disabled or the
   destination descriptor refers to another kind of file.

 - [`-EEXIST`](crate::Errno::EEXIST)

   The ring has a different designated submitter or the requested
   provided-buffer group is already in use.

 - [`-EACCES`](crate::Errno::EACCES)

   A restriction or filter forbids the operation, or the calling task
   lacks permission to install task restrictions or filters.

 - [`-EPERM`](crate::Errno::EPERM)

   The task already has restrictions or filters when installing
   task restrictions, or the caller lacks the capability to
   register a zero-copy receive queue.

 - [`-EBUSY`](crate::Errno::EBUSY)

   A resource table, event descriptor, parameter region or set of
   restrictions is already registered. A requested ring slot may
   already be occupied or the task's ring table full.

 - [`-ENXIO`](crate::Errno::ENXIO)

   The resource table to update or remove, the event descriptor
   to remove or the receive queue to control is absent.

 - [`-ENOENT`](crate::Errno::ENOENT)

   The requested provided-buffer group is absent or a single
   cancellation found no matching request.

 - [`-EFAULT`](crate::Errno::EFAULT)

   Linux could not read or write an argument or an object it
   points to. This includes a fault copying results back to the
   caller. Some operations reject a null argument with [`-EINVAL`](crate::Errno::EINVAL)
   before trying to access it.

   Linux also returns this error for a zero-length receive area
   or a nonzero element of [`zcrx_ctrl::__resv`](crate::definitions::zcrx_ctrl::__resv).

 - [`-EOVERFLOW`](crate::Errno::EOVERFLOW)

   A resource range or address calculation overflowed, pending
   entries could not fit during a resize, or Linux could not post
   a message completion.

 - [`-E2BIG`](crate::Errno::E2BIG)

   A query payload exceeds one page or a memory region requires
   more pages than Linux can represent with a signed 32-bit count.

 - [`-ERANGE`](crate::Errno::ERANGE)

   Linux reached the limit of 1,000 query entries. It checks this
   limit after processing the entry. Receive statistics can also
   overlap the refill queue or extend beyond its region.

 - [`-EMSGSIZE`](crate::Errno::EMSGSIZE)

   The filter expects more operation-specific data than Linux
   provides, or an exact size was required and the sizes differ.

 - [`-EMFILE`](crate::Errno::EMFILE)

   The requested file table exceeds the kernel limit or the
   caller's `RLIMIT_NOFILE`. Exporting a receive queue can also
   exhaust the available file descriptors.

 - [`-ENOMEM`](crate::Errno::ENOMEM)

   Linux could not allocate the necessary memory or account
   for the locked pages.

 - [`-ETIME`](crate::Errno::ETIME)

   A synchronous cancellation wait timed out.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted a cancellation wait or Linux detected
   a pending fatal signal while processing a query list.

 - [`-ENOSYS`](crate::Errno::ENOSYS)

   The kernel does not implement `io_uring_register`.

# Safety

Ensure that every memory access Linux successfully performs respects
allocation lifetimes, mutability, Rust aliasing and synchronization
rules, even if the call returns an error. An inaccessible address
can cause [`-EFAULT`](crate::Errno::EFAULT).

Supply the layout and array lengths selected by `opcode` and its flags.
Initialize every byte Linux reads, including reserved fields, trailing
entries and any objects reached through encoded addresses.
Keep output storage writable and free of conflicting accesses.
Some operations read and write the same object.

Linux copies the registration records during the call.
Memory described by those records can remain in use much longer.
Keep registered regions and buffer rings accessible while Linux uses
them. Account for outstanding requests, cloned buffers, registered
or imported references and device access before reusing memory.
Pinning pages does not prevent conflicting user space accesses.

Follow the [synchronization requirements](crate::system_calls::io_uring_setup#synchronization)
for the submission and completion queues and the publication rules for
[provided buffers](#provided-buffers) and the
[receive refill queue](#registering-a-receive-queue).
Coordinate all users of a ring when changing its layout. After a
successful resize, a pointer into an old mapping no longer locates
an entry in the active queue.

# Example

Probe the first submission opcode. The header and the entry must be
consecutive in memory, even though `argument_count` counts only the entry.

```rust
use core::mem::zeroed;
use core::ptr::from_mut;
use linux::definitions::{
    IORING_OP_NOP, IORING_REGISTER_PROBE, IO_URING_OP_SUPPORTED,
    io_uring_params, io_uring_probe, io_uring_probe_op,
};
use linux::system_calls::{close, io_uring_register, io_uring_setup};

#[repr(C)]
struct Probe {
    header: io_uring_probe,
    entry: io_uring_probe_op,
}

// SAFETY: Both objects contain only integers and must start out zeroed.
let mut params: io_uring_params = unsafe { zeroed() };
let mut probe: Probe = unsafe { zeroed() };

// SAFETY: Linux allocates the queues and writes the layout to params.
let ring = unsafe { io_uring_setup(2, &mut params) }.unwrap();

// SAFETY: The header and one entry are initialized and writable.
let result = unsafe {
    io_uring_register(ring as u32, IORING_REGISTER_PROBE, from_mut(&mut probe).cast(), 1)
};
// SAFETY: We own the descriptor returned by io_uring_setup.
unsafe { close(ring as i32) }.unwrap();

assert_eq!(result.unwrap(), 0);
assert_eq!(probe.header.ops_len, 1);
assert_eq!(probe.entry.op, IORING_OP_NOP);
assert_ne!(probe.entry.flags & IO_URING_OP_SUPPORTED, 0);
```

# Kernel version differences

## Linux 5.1

Introduced `io_uring_register` with fixed files and buffers.

## Linux 5.2

Added completion notifications through an event descriptor.

## Linux 5.5

Added updates to the fixed file table.

## Linux 5.6

Added probes, personalities and asynchronous completion notifications.

## Linux 5.10

Added ring restrictions and the operation to enable a disabled ring.

## Linux 5.12

Allowed `IORING_REGISTER_FILES_SKIP` in file updates.

## Linux 5.13

Added resource tags, the extended file and buffer registration
operations and buffer updates.

## Linux 5.14

Added io-wq worker affinity.

## Linux 5.15

Added io-wq worker limits.

## Linux 5.18

Added the task's registered-ring table. Selecting the target of
`io_uring_register` by index came later.

## Linux 5.19

Added sparse resource registration and provided-buffer rings.

## Linux 6.0

Added synchronous cancellation and fixed-file allocation ranges.

## Linux 6.3

Added `IORING_REGISTER_USE_REGISTERED_RING`.

## Linux 6.4

Allowed Linux to allocate provided-buffer rings for mapping.

## Linux 6.6

Added cancellation by submission opcode and explicit matching
by user data.

## Linux 6.8

Added provided-buffer group status.

## Linux 6.9

Added network busy-poll registration.

## Linux 6.12

Added clock selection, buffer cloning and incremental consumption
of provided buffers.

## Linux 6.13

Added queue resizing, parameter regions and cloning a range of
buffers. Introduced calls without a ring for sending messages.
Earlier kernels looked up `u32::MAX` as
an ordinary descriptor when the registered-ring bit was clear.

Added static NAPI tracking. The new `opcode` and `op_param` fields
occupy previously reserved bytes. On x86-64 and AArch64,
`io_uring_napi` kept its 16-byte size and its alignment changed
from eight bytes to four.

## Linux 6.15

Added zero-copy receive queue registration.

## Linux 6.16

Allowed DMA buffers for zero-copy receive areas.

## Linux 6.18

Introduced `IORING_REGISTER_QUERY`, with or without a ring.

## Linux 6.19

Added queue layout and zero-copy receive queries, receive queue
control, export and import.

## Linux 7.0

Added task restrictions, BPF filters and receive buffer size selection.

## Linux 7.1

Added `min_left` for incremental consumption and support for
receive queues without a network device.

## Linux 7.2

Added receive events, counters and the corresponding query.

## Linux 7.3

Allowed additional areas to be registered with a receive queue.

## Linux 7.4

Added `IORING_RSRC_UPDATE_EXTENDED` and typed buffer descriptors.
Earlier kernels reserved the word now used for `flags` in
`io_uring_rsrc_update2` and required it to be zero.

Extended task restrictions to calls made without a ring.
Linux also began checking the SQE passed to `IORING_REGISTER_SEND_MSG_RING`
against the task's submission restrictions and filters.
