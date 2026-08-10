Remove a name from a directory.

Pass zero for `flags` to remove any entry other than a directory.
To remove an empty directory, pass [`AT_REMOVEDIR`](crate::definitions::AT_REMOVEDIR).

# Path

`path` points to a NUL-terminated string of bytes.
Linux reads up to 4,096 bytes, including the terminating NUL.

If `path` begins with a slash, Linux starts at the calling
task's root directory and ignores `directory` entirely.

For a relative path, lookup starts at the directory
referred to by `directory`. A descriptor obtained
with [`openat`](crate::system_calls::openat)
and [`O_PATH`](crate::definitions::O_PATH)
can be used. Pass [`AT_FDCWD`](crate::definitions::AT_FDCWD)
to start at the current working directory.

Linux follows symbolic links in earlier components of the path.
If the last component is a symbolic link, passing zero for
`flags` removes the link itself, even if its target no longer
exists. If `link` points to a directory, trying to remove
`link/` fails with [`-ENOTDIR`](crate::Errno::ENOTDIR),
and so does trying to remove `link` with `AT_REMOVEDIR`.

# Permissions

Search permission is required on each directory along the path
and write permission on the directory containing the name.
The file itself need not be writable.

If the containing directory has the sticky bit set, the user
must also own the file or the directory, or have the `CAP_FOWNER`
capability. Linux takes the mount's ID mapping into account when
checking ownership.

# Result and side effects

Linux returns zero on success. Other hard links to the file
remain intact. Even after the last name is unlinked, open file
descriptors and existing memory mappings may keep the file alive.

Linux locks the containing directory while looking up and
unlinking the final name. Another task can replace the file
between an earlier [`openat`](crate::system_calls::openat)
and `unlinkat`, or reuse the name as soon as Linux removes it.

The call can block waiting for a lock or for I/O. A file system
can report an error after removing the name. Retrying the call
could remove a different file.

If the removal must survive a crash, call
[`fsync`](crate::system_calls::fsync#directory-entries)
on the containing directory via a descriptor
opened without `O_PATH`.

# Errors

Linux checks `flags` before reading `path`
and copies the path before looking up `directory`.

 - [`-EINVAL`](crate::Errno::EINVAL)

   `flags` contains a bit other than `AT_REMOVEDIR`,
   or `AT_REMOVEDIR` was specified and the last component was `.`.

 - [`-EFAULT`](crate::Errno::EFAULT) or [`-ENAMETOOLONG`](crate::Errno::ENAMETOOLONG)

   Linux could not read the path, or the path
   or one of its components was too long.

 - [`-ENOENT`](crate::Errno::ENOENT)

   The path is empty or a required component does not exist.

 - [`-EBADF`](crate::Errno::EBADF)

   The path is relative and `directory` is neither `AT_FDCWD`
   nor an open file descriptor.

 - [`-ENOTDIR`](crate::Errno::ENOTDIR)

   Linux needed a directory to start or continue looking up the
   path but found another type of file. `AT_REMOVEDIR` and a
   trailing slash each require the last component to be a
   directory too.

 - [`-EISDIR`](crate::Errno::EISDIR)

   Directory removal without `AT_REMOVEDIR` was attempted.
   This includes paths ending in `.` or `..` and the root directory.

 - [`-ENOTEMPTY`](crate::Errno::ENOTEMPTY)

   The directory is not empty or `AT_REMOVEDIR` was specified
   and the last component was `..`.

 - [`-ELOOP`](crate::Errno::ELOOP)

   Linux followed too many symbolic links.

 - [`-EACCES`](crate::Errno::EACCES)

   The caller lacks permission to search a directory along the path
   or to write to the containing directory.

 - [`-EPERM`](crate::Errno::EPERM)

   The sticky bit prevents removal, the containing directory
   is append-only, or the file is immutable, append-only or
   in use as a swap file.

 - [`-EOVERFLOW`](crate::Errno::EOVERFLOW)

   Linux could not map the file's user or group ID through
   the mount's ID mapping.

 - [`-EBUSY`](crate::Errno::EBUSY)

   The name is a mount point or root directory
   removal was attempted with `AT_REMOVEDIR`.

 - [`-EROFS`](crate::Errno::EROFS)

   The mount or file system containing the name is read-only.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted the operation.

File systems can report other errors, including
[`-EIO`](crate::Errno::EIO) for an I/O error.

# Safety

Every read Linux successfully performs through `path` must respect
the Rust memory model and all other invariants. Keep the bytes Linux
reads initialized and free of concurrent writes for the duration of
the call, including the terminating NUL. An inaccessible address can
simply result in `-EFAULT`. Linux retains no pointer to the string.

# Kernel version differences

## Linux 2.6.16

Introduced `unlinkat`, `AT_FDCWD` and `AT_REMOVEDIR`.

## Linux 2.6.39

Introduced `O_PATH`. A directory opened this way
can be used as the starting point for a relative path.

## Linux 5.12

Introduced ID-mapped mounts. Earlier kernels checked ownership
without translating user and group IDs through a mount.
