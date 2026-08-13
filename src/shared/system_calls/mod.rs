//! The system calls present in every Linux kernel.
//!
//! One file per system call. Functions perform
//! their exact system call and nothing else.
//! Architecture modules glob import this,
//! add their own system calls on top,
//! and may or may not override symbols.

system_calls! {
    accept4,
    bind,
    close,
    close_range,
    connect,
    epoll_create1,
    epoll_ctl,
    epoll_pwait,
    epoll_pwait2,
    exit_group,
    fsync,
    getrandom,
    getsockopt,
    io_uring_enter,
    io_uring_register,
    io_uring_setup,
    listen,
    munmap,
    openat,
    read,
    recvfrom,
    renameat2,
    sendto,
    setsockopt,
    shutdown,
    socket,
    unlinkat,
    write,
}
