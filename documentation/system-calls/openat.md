Open a file and return a new file descriptor for it.

# Path

`path` points to a NUL-terminated string of bytes.
Linux reads up to 4,096 bytes, including the terminating NUL.

If `path` begins with a slash, Linux starts at the calling task's
root directory and ignores `directory` entirely.

For a nonempty relative path, lookup starts at the directory
referred to by `directory`. Pass [`AT_FDCWD`](crate::definitions::AT_FDCWD)
to start at the current working directory.

An empty path normally results in [`-ENOENT`](crate::Errno::ENOENT).
With [`O_EMPTYPATH`](crate::definitions::O_EMPTYPATH), it refers to
the path of `directory` itself, which can even be a regular file.
With `AT_FDCWD`, it refers to the current working directory.
Linux performs the open checks again and creates a new open file
description. A null pointer does not supply an empty string.

# Flags

The low two bits of `flags`, masked by
[`O_ACCMODE`](crate::definitions::O_ACCMODE), select the access mode.
Choose one of [`O_RDONLY`](crate::definitions::O_RDONLY),
[`O_WRONLY`](crate::definitions::O_WRONLY) or
[`O_RDWR`](crate::definitions::O_RDWR). `O_RDONLY` is zero.
The remaining value, three, requests both read and write permission
checks but enables neither reading nor writing.

Linux ignores unknown flag bits. On x86_64 and AArch64, Linux
adds [`O_LARGEFILE`](crate::definitions::O_LARGEFILE) automatically.

## Path lookup

 - [`O_DIRECTORY`](crate::definitions::O_DIRECTORY) requires the path
   to resolve to a directory.
 - [`O_NOFOLLOW`](crate::definitions::O_NOFOLLOW) prevents Linux from
   following a symbolic link in the last component of the path.
   Symbolic links in earlier components are still followed.
 - [`O_PATH`](crate::definitions::O_PATH) obtains a reference to the
   path without opening the file for I/O. Linux still checks search
   permission on the directories it traverses. A descriptor for a
   directory obtained this way can be passed as `directory` to another
   `openat` call. With `O_NOFOLLOW`, the descriptor can refer to the
   symbolic link itself.

   With `O_PATH`, Linux discards all other flags except `O_DIRECTORY`,
   `O_NOFOLLOW`, `O_CLOEXEC` and `O_EMPTYPATH` before checking flag
   combinations. In particular, `O_PATH | O_CREAT` never creates a file.

## File creation

[`O_CREAT`](crate::definitions::O_CREAT) creates a regular file if
it does not already exist. Combine it with
[`O_EXCL`](crate::definitions::O_EXCL) to fail if the name is
already taken, even by a dangling symbolic link.

[`O_TMPFILE`](crate::definitions::O_TMPFILE) creates an unnamed
regular file on the file system containing the directory named by
`path`. Use `O_WRONLY` or `O_RDWR`. The file can be linked into
a directory later unless `O_EXCL` was also specified. If it remains
unnamed, Linux deletes it when the last reference is released.

`mode` is always the fourth argument. Linux takes it as a 16-bit
`umode_t` and uses only the low 12 bits (`mode & 0o7777`).
It has no effect when opening an existing file.

The calling task's umask clears permission bits in `mode`. For
example, a mode of `0o666` and a umask of `0o022` give `0o644`.
If the parent directory has a default access control list, Linux
instead inherits that list and restricts its permissions according
to `mode`. File system rules can further restrict the resulting mode.

## Other flags

 - [`O_CLOEXEC`](crate::definitions::O_CLOEXEC) sets close-on-exec
   atomically with the allocation of the descriptor.
 - [`O_TRUNC`](crate::definitions::O_TRUNC) truncates an existing
   regular file to zero bytes. Even with `O_RDONLY`, Linux checks
   for write permission and can truncate the file.
 - [`O_APPEND`](crate::definitions::O_APPEND) positions each write
   at the end of the file.
 - [`O_NONBLOCK`](crate::definitions::O_NONBLOCK), also called
   [`O_NDELAY`](crate::definitions::O_NDELAY), requests nonblocking
   operation where supported. For example, opening a FIFO with `O_WRONLY`
   normally blocks until there is a reader. With `O_NONBLOCK`, it fails
   with [`-ENXIO`](crate::Errno::ENXIO) if there are no readers.
   Regular file I/O can still block.
 - [`O_DIRECT`](crate::definitions::O_DIRECT) requests direct I/O.
   The file system may impose alignment restrictions on the buffer
   address, length and file offset.
 - [`O_DSYNC`](crate::definitions::O_DSYNC) synchronizes writes
   and the metadata needed to retrieve the data.
   [`O_SYNC`](crate::definitions::O_SYNC) includes all associated
   file metadata. It combines `O_DSYNC` with
   [`__O_SYNC`](crate::definitions::__O_SYNC).
 - [`O_NOATIME`](crate::definitions::O_NOATIME) suppresses access
   time updates on reads. Linux checks for file ownership or the
   `CAP_FOWNER` capability and returns [`-EPERM`](crate::Errno::EPERM)
   if the caller has neither.
 - [`O_NOCTTY`](crate::definitions::O_NOCTTY) prevents a terminal
   from becoming the calling process's controlling terminal.
 - [`FASYNC`](crate::definitions::FASYNC) is the file status bit
   for signal-driven I/O. Setting it here does not by itself register
   the caller for notifications.

# Result and side effects

Linux returns the lowest available file descriptor, possibly zero.
It refers to a new open file description with its own file offset
and status flags. The caller owns the descriptor and must either
transfer ownership or [`close`](crate::system_calls::close) it once.

Linux checks the flags, attempts to copy the path and reserves a
descriptor before checking whether the copy succeeded. Consequently,
`-EMFILE` can take precedence over `-EFAULT`. On failure Linux releases
any reserved descriptor. If Linux created a file before an error
occurred, the file can remain in the directory.

# Errors

 - [`-EINVAL`](crate::Errno::EINVAL)

   The flags include both `O_CREAT` and `O_DIRECTORY`, or
   [`__O_TMPFILE`](crate::definitions::__O_TMPFILE) was supplied
   without `O_DIRECTORY` or write access. `O_TMPFILE` itself
   includes `O_DIRECTORY`.

 - [`-EFAULT`](crate::Errno::EFAULT) or [`-ENAMETOOLONG`](crate::Errno::ENAMETOOLONG)

   Linux could not read the path, or the path or one of its
   components was too long.

 - [`-EBADF`](crate::Errno::EBADF)

   Linux needed `directory` to resolve the path and it was neither
   `AT_FDCWD` nor an open file descriptor.

 - [`-ENOTDIR`](crate::Errno::ENOTDIR)

   A nonempty relative path started at a descriptor for a regular
   file, a prefix component was not a directory, or `O_DIRECTORY`
   was specified for a path that did not resolve to a directory.

 - [`-ENOENT`](crate::Errno::ENOENT) or [`-EEXIST`](crate::Errno::EEXIST)

   A required path component was missing or exclusive creation
   encountered an existing name.

 - [`-ELOOP`](crate::Errno::ELOOP)

   Linux followed too many symbolic links or encountered a final
   symbolic link with `O_NOFOLLOW` and without `O_PATH`.

 - [`-EISDIR`](crate::Errno::EISDIR) or [`-EACCES`](crate::Errno::EACCES)

   The caller tried to open a directory for writing or lacked
   permission to search a directory, open a file or create it.

 - [`-EMFILE`](crate::Errno::EMFILE) or [`-ENFILE`](crate::Errno::ENFILE)

   The calling task ran out of file descriptors or Linux reached
   the system-wide open file limit.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted the open while the calling task was blocked.

File systems and devices can report other errors. For example,
a file system that does not support `O_TMPFILE` can return
[`-EOPNOTSUPP`](crate::Errno::EOPNOTSUPP).

# Safety

Every read Linux successfully performs through `path` must respect
the Rust memory model and all other invariants. Keep the bytes Linux
reads initialized and free of concurrent writes for the duration of
the call, including the terminating NUL. An inaccessible address can
simply result in `-EFAULT`. Linux retains no pointer to the string.

# Example

Obtain a descriptor for the current working directory. It can
serve as the starting point for further lookups even if the
working directory changes.

```rust
use linux::definitions::{AT_FDCWD, O_CLOEXEC, O_DIRECTORY, O_PATH};
use linux::system_calls::{close, openat};

let flags = O_PATH | O_DIRECTORY | O_CLOEXEC;
// SAFETY: the string literal is readable and NUL terminated.
let directory = unsafe { openat(AT_FDCWD, c".".as_ptr(), flags, 0) }.unwrap();

// SAFETY: the caller owns the descriptor returned above.
unsafe { close(directory) }.unwrap();
```

# Kernel version differences

## Linux 2.6.16

Introduced `openat` and `AT_FDCWD`.

## Linux 2.6.23

Introduced `O_CLOEXEC`.

## Linux 2.6.33

Introduced the current `O_SYNC`. The old `O_SYNC` bit provided
data synchronization and became `O_DSYNC`. The new `O_SYNC` includes
that bit so older kernels still provide data synchronization.

## Linux 2.6.39

Introduced `O_PATH`.

## Linux 3.11

Introduced `O_TMPFILE`.

## Linux 6.4

Started rejecting `O_CREAT | O_DIRECTORY` with `-EINVAL`.
Earlier kernels could create a regular file with this combination.

## Linux 7.2

Introduced `O_EMPTYPATH`. Earlier kernels ignored that bit
and rejected an empty path with `-ENOENT`.
