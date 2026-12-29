# liblinux

liblinux is a freestanding `no_std` Rust library
for interfacing directly with the Linux kernel.
It is designed to mirror the Linux kernel interface
exactly. It has zero dependencies and requires neither
the Rust nor the C standard library.

liblinux currently supports:

 - `x86_64`
 - `aarch64`

To use the library:

    cargo add liblinux

Example:

```rust
use linux::system_calls::write;

fn main() {
    let message = b"Hello, world!\n";

    // SAFETY: message is readable for the duration of the call.
    let result = unsafe {
        write(1, message.as_ptr(), message.len())
    };

    assert_eq!(result, Ok(message.len()));
}
```

## Documentation

liblinux features extensive [system call documentation]
derived from the Linux kernel source. Human/AI hybrid
writing.

[system call documentation]: https://github.com/matheusmoreira/liblinux/tree/master/documentation/system-calls
