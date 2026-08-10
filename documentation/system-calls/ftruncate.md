Set the size of a regular file to `length` bytes.

`descriptor` must refer to a file open for writing.
`length` must be nonnegative. Pass zero to empty
the file.

# File size and position

Shrinking the file discards the data beyond the new end.
Extending it again does not bring the data back. The added
bytes read as zeros. The file system need not actually
allocate storage for them.

The size changes for everyone who has the file open.
The file position stays where it was, even if it is
now past the end of the file.

For example, suppose you open a file for reading and writing
and seek to position 100. If you shrink the file to 10 bytes,
the next [`read`](crate::system_calls::read) returns zero bytes.
Use [`lseek`](crate::system_calls::lseek) to move the position
back into the file.

# Result and side effects

Linux returns zero on success. Changing the file size updates
the modification and status change times. Linux may also clear
the set-user-ID and set-group-ID bits and remove file capabilities.

Shrinking the file does not shorten a mapping created by
[`mmap`](crate::system_calls::mmap). Accessing a file-backed
page that now lies entirely beyond the end of the file can
raise `SIGBUS`. Coordinate with users of the mapping _before_
shrinking the file.

Linux may have to wait for a lock or for I/O to complete,
even with [`O_NONBLOCK`](crate::definitions::O_NONBLOCK).
A file system can report an error after changing the size
or other attributes of the file.

# Errors

Linux checks for a negative `length` before looking up
`descriptor`. For example, `ftruncate(-1, -1)` fails with
[`-EINVAL`](crate::Errno::EINVAL).

 - [`-EBADF`](crate::Errno::EBADF)

   `descriptor` is invalid or was opened with
   [`O_PATH`](crate::definitions::O_PATH).

 - [`-EINVAL`](crate::Errno::EINVAL)

   `length` is negative, the file is not a regular file,
   or it was not opened for writing.

   Without [`O_LARGEFILE`](crate::definitions::O_LARGEFILE),
   `length` cannot exceed 2,147,483,647 bytes. The native
   [`openat`](crate::system_calls::openat) system call on
   x86_64 and AArch64 adds this flag automatically.

   The file system may impose other restrictions. For example,
   hugetlbfs requires a multiple of the huge page size.

 - [`-EPERM`](crate::Errno::EPERM)

   The file itself is marked append-only.
   The [`O_APPEND`](crate::definitions::O_APPEND)
   flag on a writable descriptor does not by itself
   prevent truncation.

   The `F_SEAL_SHRINK` and `F_SEAL_GROW` seals prevent
   shrinking and extending the file, respectively.
   `F_SEAL_WRITE` alone permits both.

 - [`-EFBIG`](crate::Errno::EFBIG)

   Extending the file would exceed the file system's maximum
   file size or the calling process's `RLIMIT_FSIZE` limit.
   In the latter case, Linux also sends `SIGXFSZ` to the
   calling thread. By default, this signal terminates
   the process.

 - [`-ETXTBSY`](crate::Errno::ETXTBSY)

   The file is in use as a swap file.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted the operation.

 - [`-EOVERFLOW`](crate::Errno::EOVERFLOW)

   The file's owner or group ID has no valid mapping on this mount.

The file system can report additional errors, including
[`-ENOSPC`](crate::Errno::ENOSPC) for lack of space,
[`-EDQUOT`](crate::Errno::EDQUOT) for exceeding a quota
and [`-EIO`](crate::Errno::EIO) for an I/O error.

# Kernel version differences

## Linux 0.96-pre

Already provided `ftruncate` on i386.
The `length` argument was an unsigned
32-bit integer.

## Linux 2.3.31

Added a separate `ftruncate64` system call
on i386 with a signed 64-bit length.

## Linux 2.5.5

Introduced the native x86_64 entry.

## Linux 3.7

Introduced the native AArch64 entry.

## Linux 3.17

Added the `F_SEAL_SHRINK`, `F_SEAL_GROW` and `F_SEAL_WRITE` file seals.
