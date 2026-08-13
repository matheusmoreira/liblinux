Synchronize a file's data and metadata with its backing store.

`descriptor` can refer to a file opened read-only.
The request covers the entire file, regardless of
the current file position or which descriptor was
used to write the data. It includes timestamp
updates deferred by the `lazytime` mount option.

Linux waits for the file system to complete the operation
and returns zero on success. This can block even with
[`O_NONBLOCK`](crate::definitions::O_NONBLOCK).

What survives a crash depends on the file system, the storage
device and, for a network file system, the server. For example,
on tmpfs, `fsync` succeeds even though the file's contents do
not survive a reboot.

Coordinate with other writers if you need to know which changes
are included. A concurrent [`write`](crate::system_calls::write)
can modify the file while `fsync` is in progress.

# Directory entries

The file's name is stored in its directory. Synchronizing the file
does not guarantee that the directory entry will survive a crash.

For example, after creating and writing a file, call `fsync`
on the file and then on its containing directory. You can use
[`openat`](crate::system_calls::openat) with
[`O_RDONLY`](crate::definitions::O_RDONLY) and
[`O_DIRECTORY`](crate::definitions::O_DIRECTORY)
to open the directory. If you move a file between
directories, synchronize both directories.

# Writeback errors

A successful `write` can leave data in memory for Linux to
write to storage later. If that writeback fails, `fsync` can
report the error even if you used another descriptor to write
the data.

On file systems that use Linux's generic writeback error tracking,
Linux checks for new errors separately for each open file description.
Several failures can result in a single report.

If you open the same file twice, `fsync` can report the same
error on both descriptors. If you duplicate a descriptor, the
two descriptors share an open file description. Once `fsync`
reports the error on one, the other may have no error left to
report.

An error does not undo writes that have already completed.
A subsequent successful `fsync` does not mean that Linux
recovered the data it failed to write.

# Errors

 - [`-EBADF`](crate::Errno::EBADF)

   `descriptor` is invalid or was opened with
   [`O_PATH`](crate::definitions::O_PATH).

 - [`-EINVAL`](crate::Errno::EINVAL)

   The file does not support synchronization.
   Pipes, FIFOs and sockets are examples.

 - [`-EIO`](crate::Errno::EIO)

   An I/O error occurred during synchronization
   or an earlier writeback failed.

 - [`-ENOSPC`](crate::Errno::ENOSPC)

   The file system ran out of space. This can happen after
   `write` returns if the file system delays allocating storage.

 - [`-EDQUOT`](crate::Errno::EDQUOT)

   Allocating storage for the data would exceed a quota.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted the operation.

The file system can report other errors. For example, ext4 can
return [`-EROFS`](crate::Errno::EROFS) after an error forces it
into read-only mode.

# Kernel version differences

## Linux 0.99-pl10

Implemented `fsync`. In Linux 0.99-pl9, the system call
always returned [`-ENOSYS`](crate::Errno::ENOSYS).

## Linux 4.0

Introduced `lazytime`. Calling `fsync` also synchronizes
timestamps deferred by this mount option.

## Linux 4.13

Introduced writeback error tracking per open file description.
Previously, one caller could clear a shared error flag before
another caller had a chance to see it.
