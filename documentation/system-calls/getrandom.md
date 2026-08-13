Get random bytes directly from the kernel without opening files.

Writes up to `buffer_length` random bytes to `buffer`.
Pass zero for `flags` to wait until Linux has initialized
its random number generator. This usually happens early in
the boot process. Once initialized, the generator supplies
bytes without waiting for more entropy.

# Flags

[`GRND_NONBLOCK`](crate::definitions::GRND_NONBLOCK)
makes `getrandom` return [`-EAGAIN`](crate::Errno::EAGAIN)
instead of waiting for the generator to initialize.

[`GRND_INSECURE`](crate::definitions::GRND_INSECURE)
allows Linux to return random bytes before generator
initialization. Those bytes may be predictable.
Do not use this flag for cryptographic purposes.

[`GRND_RANDOM`](crate::definitions::GRND_RANDOM)
selects the default random number generator.
It is equivalent to passing zero for `flags`,
and cannot be combined with `GRND_INSECURE`.

`GRND_NONBLOCK` can be combined with either flag,
but has no effect when used with `GRND_INSECURE`.

# Result and side effects

Linux checks `flags` first, then waits for initialization
if necessary. Even if `buffer_length` is zero, the call
can block.

Linux then limits `buffer_length` to `MAX_RW_COUNT` bytes
and checks the resulting address range. `MAX_RW_COUNT` is
`INT_MAX` rounded down to a multiple of the page size.
On a system with 4 KiB pages, that's `0x7ffff000` bytes.

On success, Linux returns the number of bytes written.
For an empty buffer, this is zero.

Linux can return fewer bytes than requested. For example,
if the first page of the buffer is writable and the second
is inaccessible, Linux can return the number of bytes
written to the first page. Linux also checks for pending
signals after each page's worth of bytes and stops copying
if it finds one.

To fill the rest of the buffer, retry `getrandom`
with the address of the first unwritten byte
and the number of bytes left.

# Errors

 - [`-EINVAL`](crate::Errno::EINVAL)

   `flags` contains an unknown bit
   or `GRND_RANDOM` and `GRND_INSECURE`
   were both specified.

 - [`-EAGAIN`](crate::Errno::EAGAIN)

   The generator has yet to initialize
   and `GRND_NONBLOCK` was specified
   without `GRND_INSECURE`.

 - [`-EINTR`](crate::Errno::EINTR)

   A signal interrupted the wait for initialization.
   If the signal handler was installed with `SA_RESTART`,
   Linux restarts the system call instead.

 - [`-EFAULT`](crate::Errno::EFAULT)

   Linux rejected the address range
   or could not write even one byte
   to a nonempty buffer.

# Safety

Every write Linux successfully performs through `buffer`
must respect the Rust memory model and all other invariants.
Keep that memory writable and free of concurrent access
for the duration of the call. An inaccessible address
can simply result in `-EFAULT`. Linux does not retain
`buffer`.

The buffer can be uninitialized. If `getrandom` returns
`n`, only the first `n` bytes have been initialized by
the call.

# Kernel version differences

## Linux 3.17

Introduced `getrandom`, `GRND_NONBLOCK` and `GRND_RANDOM`.

## Linux 5.6

Introduced `GRND_INSECURE`. Previously, `GRND_RANDOM`
would select a separate source. Linux limited its output
according to the amount of entropy it estimated was available.

## Linux 5.19

Reduced the limit per call from `INT_MAX` to `MAX_RW_COUNT` bytes.
