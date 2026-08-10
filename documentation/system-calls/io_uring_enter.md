Submit requests to an io_uring instance
and optionally wait for completions.

`ring` is normally a file descriptor returned by
[`io_uring_setup`](crate::system_calls::io_uring_setup).
With [`IORING_ENTER_REGISTERED_RING`](crate::definitions::IORING_ENTER_REGISTERED_RING)
in `flags`, it is an index into the calling task's table
of registered rings. Zero is valid in either case.

Linux reads requests from the submission queue
and writes results to the completion queue.
See [Ring memory](crate::system_calls::io_uring_setup#ring-memory)
for how to access the queues.

# Submission

`to_submit` specifies how many submission queue slots Linux should process.
To wait for completions without submitting any requests, set it to zero and
set [`IORING_ENTER_GETEVENTS`](crate::definitions::IORING_ENTER_GETEVENTS)
in `flags`.

Normally Linux starts at the head of the submission queue
and stops when it has processed `to_submit` slots or when
it has reached the tail, whichever comes first. Each index
in the submission array selects an
[`io_uring_sqe`](crate::definitions::io_uring_sqe), or SQE.
With [`IORING_SETUP_NO_SQARRAY`](crate::definitions::IORING_SETUP_NO_SQARRAY),
Linux reads the SQEs directly in queue order.

With [`IORING_SETUP_SQ_REWIND`](crate::definitions::IORING_SETUP_SQ_REWIND),
Linux starts at slot zero on every call and processes up to `to_submit` slots,
limited by the size of the queue. The head and tail must remain zero.

With [`IORING_SETUP_SQE_MIXED`](crate::definitions::IORING_SETUP_SQE_MIXED),
a 128-byte operation occupies two consecutive 64-byte slots. Include both
in `to_submit`. The SQE cannot wrap around the end of the mapping. With
[`IORING_SETUP_SQE128`](crate::definitions::IORING_SETUP_SQE128),
each slot is already 128 bytes and counts as one.

A submission error can stop the batch early.
[`IORING_SETUP_SUBMIT_ALL`](crate::definitions::IORING_SETUP_SUBMIT_ALL)
allows Linux to continue with later SQEs
after a request fails to submit.

## Submission polling

With [`IORING_SETUP_SQPOLL`](crate::definitions::IORING_SETUP_SQPOLL),
a kernel thread consumes the SQEs independently of this call.

 - [`IORING_ENTER_SQ_WAKEUP`](crate::definitions::IORING_ENTER_SQ_WAKEUP)
   wakes the polling thread. See
   [Submission polling](crate::system_calls::io_uring_setup#submission-polling)
   for when to set it.
 - [`IORING_ENTER_SQ_WAIT`](crate::definitions::IORING_ENTER_SQ_WAIT)
   waits for room in the submission queue if it is full.
   A pending signal can end this wait, so check the head again.

Linux handles these flags in that order, even when `to_submit` is zero.
Both flags are ignored on rings without submission polling.

# Waiting for completions

Set [`IORING_ENTER_GETEVENTS`](crate::definitions::IORING_ENTER_GETEVENTS)
to process completions after submission. Without this flag Linux ignores
`minimum_complete`, `argument` and `argument_size`.

`minimum_complete` specifies how many slots should be occupied in the
completion queue, including entries already there. Linux limits the
requested count to the queue's capacity. A value of zero lets Linux
process pending work without waiting for more completions.

For example, to submit two requests and wait for at least one completion,
set `to_submit` to two, `minimum_complete` to one and `flags` to
`IORING_ENTER_GETEVENTS`. An earlier request can satisfy the wait.
For a request completion, the [`user_data`](crate::definitions::io_uring_cqe::user_data)
field of the completion queue entry, or [`io_uring_cqe`](crate::definitions::io_uring_cqe),
identifies the request.

With [`IORING_SETUP_CQE_MIXED`](crate::definitions::IORING_SETUP_CQE_MIXED),
a 32-byte CQE occupies two slots. A padding entry marked with
[`IORING_CQE_F_SKIP`](crate::definitions::IORING_CQE_F_SKIP)
occupies one slot and carries no result.

## Wait arguments

The interpretation of the last two arguments depends on `flags`.

 - By default, `argument` points to a temporary signal mask and
   `argument_size` gives its size in bytes. A null pointer leaves
   the mask unchanged and makes Linux ignore `argument_size`.

 - With [`IORING_ENTER_EXT_ARG`](crate::definitions::IORING_ENTER_EXT_ARG),
   `argument` points to an
   [`io_uring_getevents_arg`](crate::definitions::io_uring_getevents_arg)
   and `argument_size` must be exactly 24 bytes. `sigmask` and `ts` contain
   the addresses of the signal mask and timeout respectively, each encoded
   as a `u64`. Zero omits that input. `sigmask_sz` gives the size of the
   signal mask in bytes.

 - With both `IORING_ENTER_EXT_ARG` and
   [`IORING_ENTER_EXT_ARG_REG`](crate::definitions::IORING_ENTER_EXT_ARG_REG),
   `argument` is a byte offset into a memory region registered for wait arguments.
   The offset must be a multiple of eight bytes on x86_64 and AArch64, and the entire
   [`io_uring_reg_wait`](crate::definitions::io_uring_reg_wait) must fit in the region.
   `argument_size` must be exactly 64 bytes. A null pointer selects the object at offset
   zero. The signal mask is still passed by address. The timeout is stored directly in `ts`
   and used only if [`IORING_REG_WAIT_TS`](crate::definitions::IORING_REG_WAIT_TS) is set
   in the object's `flags`.

`IORING_ENTER_EXT_ARG_REG` alone has no effect.
Linux reports support for extended arguments through
[`IORING_FEAT_EXT_ARG`](crate::definitions::IORING_FEAT_EXT_ARG).

To register a wait region, use `io_uring_register` with
`IORING_REGISTER_MEM_REGION` and `IORING_MEM_REGION_REG_WAIT_ARG`
while the ring is disabled. Enable the ring before using it.

## Signal mask

Linux reads the extended arguments and any supplied timeout before
checking how many CQEs are available. It then runs pending work and
tries to move overflowed completions into the queue. If enough entries
are available, Linux returns without reading the signal mask or checking
its size.

Otherwise, a supplied mask must have the exact size of the kernel signal
set, eight bytes on x86_64 and AArch64. Linux temporarily replaces the
calling task's signal mask for the wait. `SIGKILL` and `SIGSTOP` cannot
be blocked. Linux restores the previous mask after the wait or,
if a signal interrupts it, as part of signal handling.

## Timeout

Both extended forms use a [`__kernel_timespec`](crate::definitions::__kernel_timespec).
By default the timeout is relative to the start of the wait.
[`IORING_ENTER_ABS_TIMER`](crate::definitions::IORING_ENTER_ABS_TIMER)
makes it an absolute deadline on the ring's clock, normally
[`CLOCK_MONOTONIC`](crate::definitions::CLOCK_MONOTONIC).
`IORING_REGISTER_CLOCK` can select
[`CLOCK_BOOTTIME`](crate::definitions::CLOCK_BOOTTIME).

Omitting the timeout allows an indefinite wait. Supplying a relative
timeout of zero makes the deadline expire immediately.

With [`IORING_FEAT_MIN_TIMEOUT`](crate::definitions::IORING_FEAT_MIN_TIMEOUT),
a nonzero `min_wait_usec` specifies an initial interval in microseconds.
Linux can return as soon as the requested count is reached. When the
interval expires, a single completion suffices. If the queue is still
empty and a later timeout was supplied, Linux can wait for just one
completion until that deadline. Without a separate timeout the initial
interval itself limits the wait.

[`IORING_ENTER_NO_IOWAIT`](crate::definitions::IORING_ENTER_NO_IOWAIT)
prevents Linux from accounting time spent asleep here as I/O wait.
It does not prevent the task from sleeping. Linux reports support through
[`IORING_FEAT_NO_IOWAIT`](crate::definitions::IORING_FEAT_NO_IOWAIT).

## Completion polling

With [`IORING_SETUP_IOPOLL`](crate::definitions::IORING_SETUP_IOPOLL)
and without `IORING_SETUP_SQPOLL`, the calling task polls for completions.
Linux ignores the ordinary signal mask. For `IORING_ENTER_EXT_ARG` it
checks the size and reads the structure, but ignores the signal mask
and timeout inside it. Registered wait arguments are rejected.

Polling can stop before `minimum_complete` is reached, for example
if a CQE is already available or there is nothing left to poll.
With both polling modes enabled, the submission thread polls for
completions and the calling task uses the ordinary wait described
above.

# Result and side effects

Normally Linux returns the number of submission slots processed.
A successful wait with no submissions returns zero. The caller must
still read the completion queue and advance its head.

For example, if an index in the submission array is out of range,
Linux advances the submission head, increments the
[`dropped`](crate::definitions::io_sqring_offsets::dropped) counter
and stops the batch. It excludes that slot from the return value and
posts no CQE for it. The call can therefore return zero even though
the submission head advanced.

An SQE with an unknown operation code counts towards the return value.
Linux reports [`-EINVAL`](crate::Errno::EINVAL) in the `res` field
of the corresponding CQE. An operation can also produce several
CQEs, or omit its CQE on success with
[`IOSQE_CQE_SKIP_SUCCESS`](crate::definitions::IOSQE_CQE_SKIP_SUCCESS).

With submission polling, Linux simply reports `to_submit`.
Read the submission head to find out how far the polling
thread has progressed.

## Ordering

Linux rejects unknown bits in `flags` before looking up `ring`.
It then checks whether the ring is enabled. If the ring has loop
operations installed, Linux runs the loop in place of the usual
submission and wait. A successful stop returns zero.

On an ordinary ring, if Linux submits fewer slots than requested,
it returns immediately, even if the count is zero and `IORING_ENTER_GETEVENTS`
was set. Otherwise Linux processes the wait arguments only after submission.

A positive submission count takes precedence over a subsequent wait
error. For example, an incorrect extended argument size can produce
three different results on the same ring with `IORING_ENTER_GETEVENTS`
and `IORING_ENTER_EXT_ARG` set.

 - With `to_submit` set to zero, Linux checks the size
   and returns [`-EINVAL`](crate::Errno::EINVAL).
 - With `to_submit` set to one and the submission queue
   empty, Linux returns zero without checking the size.
 - With `to_submit` set to one and a single
   [`IORING_OP_NOP`](crate::definitions::IORING_OP_NOP)
   queued, Linux submits it, checks the size and returns
   one.

An ordinary wait can also succeed with fewer than `minimum_complete`
slots occupied. For example, if a timeout expires or a signal
interrupts the wait, Linux returns success if the completion queue
is nonempty when it finishes waiting. Another task can consume those
completions before the caller gets to them.

Interrupting the wait does not cancel requests already submitted.
Check the queues before submitting more work.

# Errors

 - [`-EINVAL`](crate::Errno::EINVAL)

   A bit in `flags` is unknown, the calling task has no io_uring
   context for a registered ring lookup, or the index is out of range.

   Linux also rejects an incorrect extended argument size, an incorrect
   signal mask size when installing the mask, an unknown registered wait
   flag, or registered wait arguments when the caller polls for completions.

   A loop operation returned an action other than continue or stop.

 - [`-EBADF`](crate::Errno::EBADF)

   The descriptor is not open or the selected registered slot is empty.

 - [`-EOPNOTSUPP`](crate::Errno::EOPNOTSUPP)

   The descriptor is open but does not refer to an io_uring instance.

 - [`-EBADFD`](crate::Errno::EBADFD)

   The ring was created with
   [`IORING_SETUP_R_DISABLED`](crate::definitions::IORING_SETUP_R_DISABLED)
   and has yet to be enabled.

 - [`-EOWNERDEAD`](crate::Errno::EOWNERDEAD)

   The submission polling thread has exited.

 - [`-EEXIST`](crate::Errno::EEXIST)

   A task other than the designated submitter tried to submit requests
   with [`IORING_SETUP_SINGLE_ISSUER`](crate::definitions::IORING_SETUP_SINGLE_ISSUER)
   or to process deferred work with
   [`IORING_SETUP_DEFER_TASKRUN`](crate::definitions::IORING_SETUP_DEFER_TASKRUN).

 - [`-EFAULT`](crate::Errno::EFAULT)

   Linux could not read a wait argument, timeout or signal mask.
   A registered offset was misaligned, overflowed when adding the
   object size, or failed to locate a complete object in a registered
   wait region.

   Linux tried to execute a loop step that was no longer installed.

 - [`-ENOMEM`](crate::Errno::ENOMEM)

   Linux could not allocate the calling task's io_uring state.

 - [`-EAGAIN`](crate::Errno::EAGAIN)

   Linux could not allocate a request and submitted nothing.

 - [`-EBADR`](crate::Errno::EBADR)

   Linux lost one or more completions. It clears this indication
   when it returns the error to the caller.

 - [`-ETIME`](crate::Errno::ETIME)

   The wait timed out with the completion queue empty.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted the completion wait, polling or loop execution.

 - [`-ENOSYS`](crate::Errno::ENOSYS)

   The kernel does not implement `io_uring_enter`.

# Safety

The caller must ensure every memory access Linux successfully performs
respects allocation lifetimes, mutability, Rust aliasing and concurrency
rules, and all other invariants. This applies even when the call fails.

Follow the [synchronization requirements](crate::system_calls::io_uring_setup#synchronization)
for both queues. Initialize each SQE and its index, if present, before
publishing it. With submission polling Linux can start using an SQE
as soon as it is published, even before this call.

The wait arguments, including any pointed-to timeout and signal mask,
must be initialized wherever Linux reads them. An inaccessible address
may cause Linux to return [`-EFAULT`](crate::Errno::EFAULT).
Linux reads these inputs during the call. Keep a registered wait
region valid for the duration of its registration. Linux can read
the fields of a registered object separately, so synchronize any
updates with tasks using that object.

Each request imposes its own requirements on the resources it uses.
Input must be initialized wherever Linux reads it. Output buffers must
be writable and free of conflicting accesses for as long as Linux can
write to them. These obligations can outlast the system call itself.

With [`IORING_FEAT_SUBMIT_STABLE`](crate::definitions::IORING_FEAT_SUBMIT_STABLE),
data needed only for submission can be reused once Linux consumes the
SQE. For example, the array describing a vectored write can then be
reused while the buffers it describes are still in use. A submission
polling return count alone does not establish that Linux consumed the
SQE.

# Kernel version differences

## Linux 5.1

Introduced `io_uring_enter`. From Linux 5.1 through 5.3, submission
polling skipped the completion wait even with `IORING_ENTER_GETEVENTS`.

## Linux 5.4

Allowed the completion wait after submission polling.

## Linux 5.10

Introduced `IORING_ENTER_SQ_WAIT`.

## Linux 5.11

Introduced `IORING_ENTER_EXT_ARG` and `io_uring_getevents_arg`.

## Linux 5.18

Introduced `IORING_ENTER_REGISTERED_RING`.

## Linux 6.12

Introduced `IORING_ENTER_ABS_TIMER` and `min_wait_usec`.
Earlier kernels reserved the space occupied by `min_wait_usec`
in `io_uring_getevents_arg`.

## Linux 6.13

Introduced `IORING_ENTER_EXT_ARG_REG` and `io_uring_reg_wait`.

## Linux 6.15

Introduced `IORING_ENTER_NO_IOWAIT`.

## Linux 7.1

Added support for running a ring's installed loop operations.
