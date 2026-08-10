Close a range of file descriptors.

Pass zero for `flags` to close every open file descriptor
from `first` through `last`, inclusive. Linux skips numbers
that do not refer to open file descriptors.

For example, pass 3 for `first` and `u32::MAX` for `last`
to close everything except standard input, output and error.

# Flags

[`CLOSE_RANGE_EXCEPT`](crate::definitions::CLOSE_RANGE_EXCEPT)
selects the descriptors outside the specified range.
In the previous example, this would close only descriptors
0, 1 and 2. Passing `u32::MAX` for both `first` and `last`
with this flag selects _every_ open descriptor.

[`CLOSE_RANGE_CLOEXEC`](crate::definitions::CLOSE_RANGE_CLOEXEC)
sets the close-on-exec flag on the selected descriptors without
actually closing them.

[`CLOSE_RANGE_CLOEXEC_ONLY`](crate::definitions::CLOSE_RANGE_CLOEXEC_ONLY)
immediately closes the selected descriptors that are already marked close-on-exec.

Either flag can be combined with `CLOSE_RANGE_EXCEPT`.
`CLOSE_RANGE_CLOEXEC` and `CLOSE_RANGE_CLOEXEC_ONLY`
cannot be combined with each other.

# The file descriptor table

Threads normally share a file descriptor table.
Closing a descriptor or marking it close-on-exec
affects everyone sharing the table.

Pass [`CLOSE_RANGE_UNSHARE`](crate::definitions::CLOSE_RANGE_UNSHARE)
to give the calling thread a private table. Other threads keep their
descriptors and close-on-exec flags.

When copying a shared table, Linux leaves out the descriptors
to be closed. With `CLOSE_RANGE_CLOEXEC`, Linux copies all the
open descriptors and marks the selected ones in the copy. Even
if no descriptors are selected, the calling thread gets its own
table.

# Result and side effects

Linux returns zero on success, even if no descriptors
were selected.

When closing descriptors in place, Linux works from the
highest number down.

Linux releases the lock on the table between closes:
another thread can reuse a number Linux has already
passed or open a file at a number Linux is about to
close. For example: when closing all descriptors
between 5 and 10, if descriptor 8 is unused,
it is possible for a task to open descriptor
8 only for Linux to close it shortly after.

Closing a descriptor can block. Other references can keep
the open file description alive after the descriptor is gone.

Linux ignores errors that [`close`](crate::system_calls::close)
could have reported for individual descriptors. To check for
writeback errors, call [`fsync`](crate::system_calls::fsync#writeback-errors)
on the file before closing it.

# Errors

Linux checks `flags` and the range before attempting to copy
the file descriptor table. If the call returns an error,
it has neither changed the table nor installed a private copy.

 - [`-EINVAL`](crate::Errno::EINVAL)

   `flags` contains an unknown bit, `CLOSE_RANGE_CLOEXEC`
   and `CLOSE_RANGE_CLOEXEC_ONLY` were both specified,
   or `first` is greater than `last`.

 - [`-EMFILE`](crate::Errno::EMFILE)

   The private table needed for `CLOSE_RANGE_UNSHARE` would
   exceed the kernel's size limit. For example, the limit in
   `/proc/sys/fs/nr_open` may have been lowered since the
   original table was allocated.

 - [`-ENOMEM`](crate::Errno::ENOMEM)

   Linux could not allocate the private file descriptor table.

# Safety

Coordinate with everyone sharing the file descriptor table.
Closing a descriptor or marking it close-on-exec must respect
the invariants of every live Rust or foreign value that refers
to it. With `CLOSE_RANGE_EXCEPT`, this applies to descriptors
outside the range.

Treat every descriptor closed by a successful call as consumed.
Marking a descriptor close-on-exec leaves ownership unchanged.
On error, the call consumes no descriptors.

With `CLOSE_RANGE_UNSHARE`, account for descriptors retained
and those opened later. The same number can come to refer
to different files in different threads. Moving an owning
value to another thread could then cause it to close the
wrong file when dropped.

# Kernel version differences

## Linux 5.9

Introduced `close_range` and `CLOSE_RANGE_UNSHARE`.

## Linux 5.11

Introduced `CLOSE_RANGE_CLOEXEC`.

## Linux 7.4

Introduced `CLOSE_RANGE_EXCEPT` and `CLOSE_RANGE_CLOEXEC_ONLY`.
Earlier kernels closed descriptors in ascending order.
