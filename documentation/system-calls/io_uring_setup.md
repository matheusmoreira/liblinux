Create an io_uring instance with submission and completion queues.

This function performs the `io_uring_setup` system call exactly once.
It does not map the queues or retry with different flags.

# Parameters and queue sizes

`parameters` is an input/output pointer to an
[`io_uring_params`](crate::definitions::io_uring_params)
structure.

The contents should be zeroed, then `flags` must be
set alongside any other inputs required by those flags.
All elements of `resv` are reserved and _must_ be zero.

`entries` specifies the number of submission queue entries, or SQEs.
It must be nonzero. Its value is rounded up to a power of two and
the result is written to `sq_entries`, whose input value is ignored
and ultimately overwritten.

`cq_entries` nominally specifies the completion queue entries, or CQEs.
By default, Linux ignores this value and simply allocates twice as many
CQEs as SQEs. For example, requesting three SQEs results in four SQEs
and eight CQEs. With [`IORING_SETUP_CQSIZE`](crate::definitions::IORING_SETUP_CQSIZE),
Linux uses a nonzero `cq_entries` as the completion queue size. The value
is rounded up to the next power of two, and then rejected if it is still
smaller than the submission queue size. In either case, Linux writes out
the actual completion queue size to `cq_entries`.

Linux limits the submission queue to 32,768 entries
and the completion queue to 65,536 entries. Larger
requests are rejected unless [`IORING_SETUP_CLAMP`](crate::definitions::IORING_SETUP_CLAMP)
is set, in which case Linux limits each request to
its maximum before rounding up.

Linux returns a bitmask of supported `IORING_FEAT_*` features
in `features`, whose bits can be individually tested. The running
kernel may report features unknown to this crate.

# Ring memory

Linux returns byte offsets in
[`sq_off`](crate::definitions::io_sqring_offsets) and
[`cq_off`](crate::definitions::io_cqring_offsets).
Offsets must be added to the base address of the
corresponding ring. For example, `cq_off.cqes`
locates the first CQE.

Normally, Linux itself will allocate the memory.
Use [`mmap`](crate::system_calls::mmap) with the
returned descriptor and [`MAP_SHARED`](crate::definitions::MAP_SHARED)
to access it.

 - [`IORING_OFF_SQ_RING`](crate::definitions::IORING_OFF_SQ_RING)
   selects the submission ring. By default, `sq_off.array` locates
   an array of `sq_entries` indices of type `u32`. Each index selects
   an SQE in a separate mapping.
 - [`IORING_OFF_CQ_RING`](crate::definitions::IORING_OFF_CQ_RING)
   selects the completion ring, including the CQEs.
 - [`IORING_OFF_SQES`](crate::definitions::IORING_OFF_SQES)
   selects the SQEs themselves.

When Linux reports
[`IORING_FEAT_SINGLE_MMAP`](crate::definitions::IORING_FEAT_SINGLE_MMAP),
one mapping at `IORING_OFF_SQ_RING` large enough to cover both rings
suffices. The SQEs still need their own mapping.

For example, with all setup flags clear, the submission ring needs
`sq_off.array + 4 * sq_entries` bytes and the completion ring needs
`cq_off.cqes + 16 * cq_entries` bytes. Use the larger of those two
lengths for a shared ring mapping. The SQEs need `64 * sq_entries`
bytes. Use the counts Linux returned for all three calculations.

With [`IORING_SETUP_NO_MMAP`](crate::definitions::IORING_SETUP_NO_MMAP),
two writable regions at nonzero, page-aligned userspace addresses must
be supplied: `sq_off.user_addr` points to the SQEs, and `cq_off.user_addr`
points to the combined ring storage, including both rings' control fields,
the CQEs and the submission index array, if present. Linux pins these pages
for writing. Size both regions for the rounded queue counts, entry sizes
and kernel layout, including padding up to whole pages. There is no way
to specify their lengths.

# Synchronization

The calling task and Linux share both rings, whether the caller maps
them with `mmap` or supplies the memory with `IORING_SETUP_NO_MMAP`.
Accesses to the head, tail and flags in each ring _must_ be atomic
and properly aligned. If several threads submit entries or consume
completions, they must also synchronize their access to the queue.

Normally, the head and tail are `u32` counters and may wrap around,
so the number of occupied slots is given by `tail.wrapping_sub(head)`.
Use `head & ring_mask` and `tail & ring_mask` to locate corresponding
slots. Apply the mask only when indexing the ring.

## Submission queue

The caller advances the tail of the submission queue as it adds entries.
Linux advances the head as it consumes them. Before reusing a slot, load
the head with acquire ordering to check that Linux has consumed the entry.
After initializing the SQEs and any corresponding entries in the submission
index array, store the new tail with release ordering.

With [`IORING_SETUP_SQ_REWIND`](crate::definitions::IORING_SETUP_SQ_REWIND),
the submission head and tail must remain zero. Any other value is undefined
behavior. Each `io_uring_enter` submits from slot zero using the count supplied
to the call.

## Completion queue

Linux advances the tail of the completion queue as it adds entries.
The caller advances the head as it consumes them. Load the tail
with acquire ordering before reading the new CQEs. After reading
them, store the new head with release ordering. Linux can then
reuse those slots.

## Submission polling

With [`IORING_SETUP_SQPOLL`](crate::definitions::IORING_SETUP_SQPOLL),
issue a full memory barrier after storing the submission tail and
before checking `IORING_SQ_NEED_WAKEUP` in the submission ring flags.
If set, call `io_uring_enter` with `IORING_ENTER_SQ_WAKEUP` to wake
the polling thread.

Before going to sleep, the polling thread sets this flag and
checks the queue again. Without the barrier, the caller could
miss the flag while the polling thread still sees the old tail.
The thread could then go to sleep with entries waiting in the queue.

# Flags

## Entry layout

An SQE normally occupies 64 bytes and a CQE 16 bytes,
but their sizes can be doubled to 128 and 32 bytes
respectively via [`IORING_SETUP_SQE128`](crate::definitions::IORING_SETUP_SQE128)
and [`IORING_SETUP_CQE32`](crate::definitions::IORING_SETUP_CQE32).

[`IORING_SETUP_SQE_MIXED`](crate::definitions::IORING_SETUP_SQE_MIXED)
and [`IORING_SETUP_CQE_MIXED`](crate::definitions::IORING_SETUP_CQE_MIXED)
allow both sizes in their corresponding queues. Large entries take two slots.
The returned queue size counts 64/16 byte slots. Each mixed queue must have
enough capacity for at least two slots. The double size flags cannot be used
with their corresponding mixed queues.

[`IORING_SETUP_NO_SQARRAY`](crate::definitions::IORING_SETUP_NO_SQARRAY)
removes the submission index array. Linux then consumes SQEs directly
from the queue in order. `sq_off.array` is ignored in this mode.

[`IORING_SETUP_SQ_REWIND`](crate::definitions::IORING_SETUP_SQ_REWIND)
starts each batch at the beginning of the [submission queue](#submission-queue).
It requires `IORING_SETUP_NO_SQARRAY` and excludes `IORING_SETUP_SQPOLL`.

## Polling

[`IORING_SETUP_IOPOLL`](crate::definitions::IORING_SETUP_IOPOLL)
requests polling for I/O completions. Polled reads and writes
require support from the underlying device.

With [`IORING_SETUP_HYBRID_IOPOLL`](crate::definitions::IORING_SETUP_HYBRID_IOPOLL),
Linux briefly delays polling. This requires `IORING_SETUP_IOPOLL`.

[`IORING_SETUP_SQPOLL`](crate::definitions::IORING_SETUP_SQPOLL)
uses a kernel thread to poll for submissions. `sq_thread_idle`
specifies how many milliseconds the thread may poll while idle
before sleeping. Zero defaults to one second. See
[Submission polling](#submission-polling) for when to wake the thread.

[`IORING_SETUP_SQ_AFF`](crate::definitions::IORING_SETUP_SQ_AFF)
requires `IORING_SETUP_SQPOLL`. When starting a new polling thread,
Linux binds it to `sq_thread_cpu`. The CPU must be online and allowed
by the caller's cpuset.

[`IORING_SETUP_ATTACH_WQ`](crate::definitions::IORING_SETUP_ATTACH_WQ)
takes an open io_uring file descriptor in `wq_fd`. Without `IORING_SETUP_SQPOLL`,
Linux merely checks that the descriptor refers to a ring. With `IORING_SETUP_SQPOLL`,
the other ring must also use submission polling. Linux reuses its polling thread if
the two rings were created in the same thread group. If not, Linux starts a new thread.
A shared thread uses the longest of the idle intervals.

## Submission and completion

[`IORING_SETUP_R_DISABLED`](crate::definitions::IORING_SETUP_R_DISABLED)
starts the ring disabled. Enable it with `IORING_REGISTER_ENABLE_RINGS`
before submitting requests.

[`IORING_SETUP_SINGLE_ISSUER`](crate::definitions::IORING_SETUP_SINGLE_ISSUER)
restricts submissions through `io_uring_enter` to the creating task or,
for a ring created disabled, the task that enables it. With `IORING_SETUP_SQPOLL`,
the polling thread performs submissions.

[`IORING_SETUP_SUBMIT_ALL`](crate::definitions::IORING_SETUP_SUBMIT_ALL)
lets Linux continue with later SQEs in a batch after a submission error.

[`IORING_SETUP_COOP_TASKRUN`](crate::definitions::IORING_SETUP_COOP_TASKRUN)
lets the submitting task process completion work on its next transition
into the kernel without interrupting it in userspace.
[`IORING_SETUP_DEFER_TASKRUN`](crate::definitions::IORING_SETUP_DEFER_TASKRUN)
defers that work until the submitter calls `io_uring_enter`
with `IORING_ENTER_GETEVENTS`. It requires `IORING_SETUP_SINGLE_ISSUER`.
[`IORING_SETUP_TASKRUN_FLAG`](crate::definitions::IORING_SETUP_TASKRUN_FLAG)
reports pending work through `IORING_SQ_TASKRUN` in the submission ring flags.
It requires either `IORING_SETUP_COOP_TASKRUN` or `IORING_SETUP_DEFER_TASKRUN`.
None of these three task work flags can be combined with `IORING_SETUP_SQPOLL`.

# Result and side effects

Ordinarily, success returns an owned, read/write, close-on-exec
file descriptor. Release it with [`close`](crate::system_calls::close).

[`IORING_SETUP_REGISTERED_FD_ONLY`](crate::definitions::IORING_SETUP_REGISTERED_FD_ONLY)
requires `IORING_SETUP_NO_MMAP`. Success then returns an index into the calling task's
registered-ring table. Use `IORING_ENTER_REGISTERED_RING` with `io_uring_enter` and
`IORING_REGISTER_USE_REGISTERED_RING` with `io_uring_register` to select the ring.
Release the slot with `IORING_UNREGISTER_RING_FDS`. Passing the index to `close`
can close an unrelated descriptor. Zero is a valid result in either mode.

# Ordering and interposition

Linux checks `kernel.io_uring_disabled` before reading `parameters`.
A value of 2 denies creation to everyone. A value of 1 requires
`CAP_SYS_ADMIN` or membership in the group specified by
`kernel.io_uring_group`. Even with a value of 0,
a Linux security module can deny creation.

Linux copies the entire structure before checking `resv`, `flags`
or `entries`. An input fault therefore takes precedence over a zero
entry count. Linux prepares the queues and any polling thread, then
copies the results back through `parameters` before installing the
descriptor or registered-ring index.

A failed output copy may have written part of the structure.
Later failures can leave the entire output in place. Even
failures before the output copy can modify ring memory.

# Errors

 - [`-EPERM`](crate::Errno::EPERM)

   System policy denies creation of the ring.

 - [`-EFAULT`](crate::Errno::EFAULT)

   Linux could not read or write `parameters`, a required
   `user_addr` was zero, or Linux could not pin the entire
   supplied region for writing.

 - [`-EINVAL`](crate::Errno::EINVAL)

   An element of `resv` is nonzero, a flag is unknown, a flag
   combination or queue size is invalid, or a supplied region
   is misaligned. Linux also rejects an invalid polling CPU
   or an open `wq_fd` that does not refer to a suitable ring.

 - [`-EOVERFLOW`](crate::Errno::EOVERFLOW)

   A mixed queue has fewer than two slots,
   or the computation of a region's size
   or end address overflowed.

 - [`-ENXIO`](crate::Errno::ENXIO)

   `IORING_SETUP_ATTACH_WQ` selected a descriptor that is not open,
   or the polling thread Linux tried to attach to is shutting down.

 - [`-ENOMEM`](crate::Errno::ENOMEM)

   Linux could not allocate memory for the ring.

 - [`-ENFILE`](crate::Errno::ENFILE)

   The system-wide limit on open file objects has been reached.

 - [`-EMFILE`](crate::Errno::EMFILE)

   The calling task has no file descriptor available within its limit.

 - [`-EBUSY`](crate::Errno::EBUSY)

   `IORING_SETUP_REGISTERED_FD_ONLY` was requested
   but the calling task's registered-ring table has
   no free slot.

 - [`-ENOSYS`](crate::Errno::ENOSYS)

   The kernel does not implement `io_uring_setup`.

Security checks, page pinning and thread creation can return other errors.

# Safety

The caller must ensure every memory access Linux successfully performs
through `parameters` or either `user_addr` respects allocation lifetimes,
mutability, Rust aliasing and concurrency rules, and all other invariants.
This obligation applies even when the call returns an error.

Linux only needs the `io_uring_params` structure during the call.
It must be initialized wherever Linux reads it and writable wherever
Linux writes it. The pointer need not be dereferenceable by Rust merely
to issue the system call. An inaccessible address may cause Linux to
return [`-EFAULT`](crate::Errno::EFAULT).

With `IORING_SETUP_NO_MMAP`, Linux can continue accessing the supplied
memory after the call returns, so the contents must remain valid for as
long as Linux is using it.

The [synchronization requirements](#synchronization) apply to both
kernel-allocated and caller-provided ring memory.

# Kernel version differences

## Linux 5.1

Introduced `io_uring_setup`, `io_uring_enter` and `io_uring_register`.

Linux installs the descriptor _before_ copying the results to userspace.
An output fault could leave an open descriptor without returning its number.

## Linux 5.4

Introduced `IORING_FEAT_SINGLE_MMAP`.

## Linux 5.5

Introduced `IORING_SETUP_CQSIZE`.

## Linux 5.6

Introduced `IORING_SETUP_CLAMP`.

## Linux 5.7

Installs the descriptor _after_ the copy.
Output faults no longer leave open descriptors.

## Linux 6.5

Introduced `IORING_SETUP_NO_MMAP` and `IORING_SETUP_REGISTERED_FD_ONLY`.
