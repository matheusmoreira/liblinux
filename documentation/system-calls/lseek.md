Change the file position and return the resulting offset.

The position belongs to the open file description referred to
by `descriptor`. Duplicating a file descriptor shares the position.
Opening the same file again gives the new descriptor its own position.

# Seek origins

For a regular file, offsets count bytes
from the beginning of the file. `whence`
specifies how to interpret `offset`.

 - [`SEEK_SET`](crate::definitions::SEEK_SET) sets the position to `offset`.
 - [`SEEK_CUR`](crate::definitions::SEEK_CUR) adds `offset` to the
   current position. An offset of zero queries the current position.
 - [`SEEK_END`](crate::definitions::SEEK_END) adds `offset` to the
   current size of the file.

A negative `offset` counts back from the current position with
`SEEK_CUR` or from the end of the file with `SEEK_END`. For example,
`-10` with `SEEK_END` on a 100-byte file sets the position to 90
and returns 90, even if the previous position was 0. The _resulting_
position must be nonnegative and within the limits of the file system.

Seeking past the end of a file does not extend it. A subsequent
[`read`](crate::system_calls::read) there returns zero bytes as
long as the position is still at or beyond the end of the file.
If a [`write`](crate::system_calls::write) extends the file from
that position, the gap between the former end of the file and the
new data reads as zeros. With [`O_APPEND`](crate::definitions::O_APPEND),
each write starts at the end of the file regardless of previous seeks.

# Data and holes

Two other values of `whence` search the file starting at `offset`,
measured from the beginning of the file. On success, Linux sets
the position to the offset it found and returns it.

 - [`SEEK_DATA`](crate::definitions::SEEK_DATA) finds the next byte
   of data. If `offset` already points to data, Linux returns `offset`.
 - [`SEEK_HOLE`](crate::definitions::SEEK_HOLE) finds the next hole.
   If `offset` is already in a hole, Linux returns `offset`. If there
   are no more holes within the file, Linux returns the file size.

The search must start at a nonnegative offset
smaller than the file size. In particular,
`SEEK_HOLE` can return the file size, but
starting the search there fails with
[`-ENXIO`](crate::Errno::ENXIO).

A hole reads as zeros. A range that reads as zeros may still be
reported as data. The file system decides which ranges to report
as holes. Linux's generic implementation treats the entire file
as data followed by a single hole at the end.

# Result and side effects

Linux serializes changes to the shared position of a regular file.
Another thread or process sharing the position can change it between
a seek and a subsequent read or write. Synchronize the whole sequence
if the I/O must use the position just selected.

The file's seek operation determines which origins it supports
and what the positions mean. Directory positions, for example,
can be opaque values used to resume reading entries. A device may
even accept a seek and return the current position unchanged.

Some special files use all 64 bits of the position. For example,
a `SEEK_SET` to `-1` on `/proc/<pid>/mem` sets the position to that
bit pattern and returns `-1`. On x86_64 and AArch64 there is no
separate error flag. Positions in the range `-4095..=-1` are
indistinguishable from negated error numbers. In this example the
result is decoded as [`-EPERM`](crate::Errno::EPERM) even though the
position changed.

# Errors

Linux looks up `descriptor` first, checks `whence` and then checks
whether the file is seekable. Only then does it invoke the file's
seek operation, which may block or report additional errors.
Even with [`O_NONBLOCK`](crate::definitions::O_NONBLOCK), Linux
may have to wait for a lock.

 - [`-EBADF`](crate::Errno::EBADF)

   `descriptor` is invalid or was opened with
   [`O_PATH`](crate::definitions::O_PATH).

 - [`-EINVAL`](crate::Errno::EINVAL)

   `whence` exceeds [`SEEK_MAX`](crate::definitions::SEEK_MAX),
   the file does not support the requested origin, or the
   resulting position is outside the file's permitted range.

 - [`-ESPIPE`](crate::Errno::ESPIPE)

   The file does not support seeking.
   Pipes, FIFOs and sockets are examples.

 - [`-ENXIO`](crate::Errno::ENXIO)

   A search for data or a hole starts at or beyond the end of
   the file, or `SEEK_DATA` finds no data at or after `offset`.

# Kernel version differences

## Linux 0.01

Already provided `lseek` with `SEEK_SET`, `SEEK_CUR` and `SEEK_END`.

## Linux 2.5.5

Introduced the native x86_64 entry.

## Linux 3.1

Added `SEEK_DATA` and `SEEK_HOLE`, raising `SEEK_MAX` from
`SEEK_END` to `SEEK_HOLE`. Support varies by file system.

## Linux 3.7

Introduced the native AArch64 entry.

## Linux 3.14

Added locking of the shared file position for regular files.
Earlier kernels could lose position updates when several tasks
used the same open file description concurrently.
