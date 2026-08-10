Rename a file or move it to another directory.

Pass zero for `flags` to rename `old_path` to `new_path`.
If the destination already exists, Linux replaces it atomically.

A directory can replace only an empty directory.
A file of any other type can replace any file
except a directory.

# Paths

`old_path` and `new_path` each point to a NUL-terminated string
of bytes. Linux reads up to 4,096 bytes from each, including
the terminating NUL.

Linux looks up each relative path starting at the corresponding
directory, `old_directory` for `old_path` and `new_directory`
for `new_path`. These file descriptors can be obtained via
[`openat`](crate::system_calls::openat) with [`O_PATH`](crate::definitions::O_PATH).
Pass [`AT_FDCWD`](crate::definitions::AT_FDCWD) to start
at the current working directory.

If either path begins with a slash, Linux starts at the calling
task's root directory and ignores the corresponding descriptor.
Both containing directories must be on the same mount. Two mounts
of the same file system count as separate mounts.

Linux follows symbolic links in earlier components of each path.
If the last component is a symbolic link, Linux moves or replaces
the link itself, even if its target no longer exists.

A trailing slash on either path requires the file being moved
to be a directory. When exchanging two names, a trailing slash
on either path requires that particular entry to be a directory.

# Flags

[`RENAME_NOREPLACE`](crate::definitions::RENAME_NOREPLACE)
prevents Linux from replacing an existing entry. Checking whether
the name is available and then renaming the file in a separate
call would give another task time to take the name.

[`RENAME_EXCHANGE`](crate::definitions::RENAME_EXCHANGE)
atomically exchanges two existing names. The files can be
of different types. For example, a nonempty directory and
a symbolic link can trade places.

[`RENAME_WHITEOUT`](crate::definitions::RENAME_WHITEOUT)
creates a whiteout at the old name as part of the same atomic
operation. In a layered file system, moving a file in the upper
layer could expose a file of the same name in a lower layer.
The whiteout keeps that file hidden. On tmpfs, the whiteout
is a character device with major and minor numbers both zero.
Creating a whiteout does not itself require `CAP_MKNOD`.

`RENAME_NOREPLACE` and `RENAME_WHITEOUT` can be combined.
`RENAME_EXCHANGE` must be used alone. The file system must
support the requested operation.

# Permissions

Search permission is required on each directory along both paths
and write permission on both containing directories. Moving a
directory to another parent also requires write permission on
the directory being moved so Linux can update its `..` entry.
In an exchange this applies to each directory that changes parents.

If a containing directory has the sticky bit set, removing a
name from it requires ownership of the file or the directory,
or the `CAP_FOWNER` capability. Linux takes the mount's ID
mapping into account when checking ownership.

# Result and side effects

Linux returns zero on success.

If both paths refer to the same inode, for example through two
hard links, Linux leaves both names in place and returns zero.
Even with `RENAME_WHITEOUT`, no whiteout is created in this case.
`RENAME_NOREPLACE` still fails with [`-EEXIST`](crate::Errno::EEXIST).

Open file descriptors and existing memory mappings continue
to refer to the same files, including a file whose last name
was replaced.

Linux locks the containing directories while looking up the
final names and performing the rename. Another task can still
replace either file between an earlier `openat` and `renameat2`.

The call can block waiting for a lock or for I/O. On some file
systems an interrupted request may already have taken effect.
Repeating an exchange could put the files right back where
they started.

If the rename must survive a crash, call
[`fsync`](crate::system_calls::fsync#directory-entries)
on the containing directory. If the file
changed directories, synchronize both.

# Errors

Linux tries to copy `old_path` and then `new_path` before
checking `flags`. Invalid bits or combinations of flags
take precedence over errors copying either path.

Linux looks up the directory containing the old name first,
then the one containing the new name. It checks that the
mounts match before looking up either final name.

 - [`-EINVAL`](crate::Errno::EINVAL)

   A flag or combination of flags is invalid, the file system
   does not support the requested flags, or the move would
   make a directory its own ancestor.

 - [`-EFAULT`](crate::Errno::EFAULT)

   Linux could not read a path.

 - [`-ENAMETOOLONG`](crate::Errno::ENAMETOOLONG)

   A path or one of its components was too long.

 - [`-ENOENT`](crate::Errno::ENOENT)

   A path is empty or a required component does not exist.
   With `RENAME_EXCHANGE`, the destination must exist too.

 - [`-EBADF`](crate::Errno::EBADF)

   A path is relative and the corresponding descriptor
   is neither `AT_FDCWD` nor an open file descriptor.

 - [`-EXDEV`](crate::Errno::EXDEV)

   The containing directories are on different mounts.
   OverlayFS can also report this error within a single mount
   when moving a directory from a lower layer.

 - [`-EEXIST`](crate::Errno::EEXIST)

   `RENAME_NOREPLACE` was specified and the destination exists.
   This includes a dangling symbolic link.

 - [`-ENOTDIR`](crate::Errno::ENOTDIR)

   Linux found a file of another type where it needed a directory
   to start or continue looking up a path, or where a trailing
   slash required one. A directory cannot replace a file of
   another type either.

 - [`-EISDIR`](crate::Errno::EISDIR)

   The move would replace a directory with a file of another type.

 - [`-ENOTEMPTY`](crate::Errno::ENOTEMPTY)

   The directory being replaced is not empty.

 - [`-ELOOP`](crate::Errno::ELOOP)

   Linux followed too many symbolic links.

 - [`-EACCES`](crate::Errno::EACCES)

   The caller lacks search or write permission on a directory.

 - [`-EPERM`](crate::Errno::EPERM)

   The sticky bit prevents removal of a name, its containing
   directory is append-only, or a file is immutable, append-only
   or in use as a swap file.

 - [`-EOVERFLOW`](crate::Errno::EOVERFLOW)

   Linux could not map a user or group ID
   through the mount's ID mapping.

 - [`-EBUSY`](crate::Errno::EBUSY)

   A name is a mount point, or a path ends in `.` or `..`
   or consists entirely of slashes. With `RENAME_NOREPLACE`,
   Linux reports `-EEXIST` for such a destination.

 - [`-EROFS`](crate::Errno::EROFS)

   The mount or file system is read-only.

 - [`-EMLINK`](crate::Errno::EMLINK)

   Moving a directory would exceed its new parent's link limit.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted the operation.

File systems can report other errors, including
[`-ENOSPC`](crate::Errno::ENOSPC) for lack of space and
[`-EIO`](crate::Errno::EIO) for an I/O error.

# Safety

Every read Linux successfully performs through `old_path` or
`new_path` must respect the Rust memory model and all other
invariants, even when `flags` is invalid. Keep the bytes Linux
reads initialized and free of concurrent writes for the duration
of the call, including both terminating NULs. An inaccessible
address can simply result in `-EFAULT`. Linux retains neither
pointer.

# Kernel version differences

## Linux 3.15

Introduced `renameat2`, `RENAME_NOREPLACE` and `RENAME_EXCHANGE`.

## Linux 3.18

Introduced `RENAME_WHITEOUT`.

## Linux 5.8

Removed the `CAP_MKNOD` requirement for `RENAME_WHITEOUT`.

## Linux 5.11

Linux began copying both paths before checking `flags`.
Earlier kernels rejected invalid flags before reading either path.

## Linux 5.12

Introduced ID-mapped mounts. Earlier kernels checked ownership
without translating user and group IDs through a mount.

## Linux 7.0

Linux copies `old_path` before `new_path`. From Linux 5.11
through 6.19, either path could be copied first.
