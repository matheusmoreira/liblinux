//! Shared Linux kernel definitions
//!
//! Architecture modules re-export shared definitions
//! when they are binary compatible and provide local
//! replacements when they are not.
//!
//! Every definition records the earliest kernel release
//! that is known to provide it with its current value.

// Match the Linux kernel's definitions
#![allow(non_camel_case_types)]
// Linux kernel defines AF_DECnet and PF_DECnet
#![allow(non_upper_case_globals)]

// Time definitions.

/// System-wide wall clock measured from the Unix epoch
/// and using Coordinated Universal Time (UTC).
///
/// Its frequency is adjusted by the kernel's timekeeping
/// mechanisms as well as NTP.  It can become discontinuous
/// due to leap seconds or a sufficiently privileged user
/// space program setting the clock.
///
/// Linux >= 2.5.63
pub const CLOCK_REALTIME: crate::ClockID = 0;

/// Monotonic time since system boot, excluding suspend.
///
/// This clock cannot be set and is not affected by
/// discontinuous changes to [`CLOCK_REALTIME`].
/// Linux may adjust its rate as part of kernel
/// timekeeping and NTP.
///
/// In a time namespace, Linux adds its monotonic offset
/// to the value returned to the calling task.
///
/// Linux >= 2.5.63
pub const CLOCK_MONOTONIC: crate::ClockID = 1;

/// Scheduler execution time consumed by the calling thread group.
///
/// Linux implements this as the `CPUCLOCK_SCHED` CPU clock
/// for the caller's thread group, so it measures scheduler
/// runtime accumulated by all tasks in that group rather
/// than elapsed wall clock time.
///
/// Linux reports one nanosecond resolution for this clock
/// because the true resolution of the underlying scheduler
/// clock is not exported.
///
/// Linux >= 2.5.63
pub const CLOCK_PROCESS_CPUTIME_ID: crate::ClockID = 2;

/// Scheduler execution time consumed by the calling task.
///
/// Linux implements this as the `CPUCLOCK_SCHED` CPU clock
/// for the calling task, so it measures scheduler runtime
/// rather than elapsed wall clock time.
///
/// Linux reports one nanosecond resolution for this clock
/// because the true resolution of the underlying scheduler
/// clock is not exported.
///
/// Linux >= 2.5.63
pub const CLOCK_THREAD_CPUTIME_ID: crate::ClockID = 3;

/// Raw monotonic time since system boot, excluding suspend.
///
/// This clock runs at the rate of the underlying hardware
/// clock source without NTP frequency corrections for clock
/// drift. It is unaffected by discontinuous changes to
/// [`CLOCK_REALTIME`].
///
/// In a time namespace, Linux adds its monotonic offset
/// to the value returned to the calling task.
///
/// Linux >= 2.6.28
pub const CLOCK_MONOTONIC_RAW: crate::ClockID = 4;

/// Coarse, low resolution version of [`CLOCK_REALTIME`].
///
/// Linux returns a cached time from the last timer tick
/// instead of reading the current hardware clock source.
/// This makes the clock cheaper to read but less current.
/// Its reported resolution is the kernel's low resolution
/// tick granularity.
///
/// Linux >= 2.6.32
pub const CLOCK_REALTIME_COARSE: crate::ClockID = 5;

/// Coarse, low resolution version of [`CLOCK_MONOTONIC`].
///
/// Linux returns a cached time from the last timer tick
/// instead of reading the current hardware clock source.
/// This makes the clock cheaper to read but less current.
/// Its reported resolution is the kernel's low resolution
/// tick granularity.
///
/// In a time namespace, Linux adds its monotonic offset
/// to the value returned to the calling task.
///
/// Linux >= 2.6.32
pub const CLOCK_MONOTONIC_COARSE: crate::ClockID = 6;

/// Monotonic time since system boot, including suspend.
///
/// This clock has the same timekeeping basis as [`CLOCK_MONOTONIC`]
/// but continues to account for time while the system is suspended.
///
/// In a time namespace, Linux adds its boot time offset
/// to the value returned to the calling task.
///
/// Linux >= 2.6.39
pub const CLOCK_BOOTTIME: crate::ClockID = 7;

/// Alarm clock using the [`CLOCK_REALTIME`] timebase.
///
/// Timers using this clock can wake a suspended system
/// through the alarm timer RTC. Reading the clock also
/// requires Linux to have selected a usable RTC that is
/// capable of system wake up.
///
/// Linux >= 3.0
pub const CLOCK_REALTIME_ALARM: crate::ClockID = 8;

/// Alarm clock using the [`CLOCK_BOOTTIME`] timebase.
///
/// Timers using this clock can wake a suspended system
/// through the alarm timer RTC. Reading the clock also
/// requires Linux to have selected a usable RTC that is
/// capable of system wake up.
///
/// In a time namespace, Linux adds its boot time offset
/// to the value returned to the calling task.
///
/// Linux >= 3.0
pub const CLOCK_BOOTTIME_ALARM: crate::ClockID = 9;

/// Reserved identifier formerly used by the removed SGI cycle clock.
///
/// Linux >= 2.6.12
pub const CLOCK_SGI_CYCLE: crate::ClockID = 10;

/// International Atomic Time derived from [`CLOCK_REALTIME`].
///
/// This clock follows Linux system timekeeping and frequency
/// steering but applies the configured TAI offset. Unlike UTC
/// real time, TAI does not jump due to leap second updates.
/// The TAI offset can be changed through Linux's time
/// adjustment interfaces.
///
/// Linux >= 3.10
pub const CLOCK_TAI: crate::ClockID = 11;

/// Boundary after the legacy clock identifier range.
///
/// Also the first auxiliary clock identifier on Linux >= 6.17.
///
/// Linux >= 2.6.12
pub const MAX_CLOCKS: crate::ClockID = 16;

/// First auxiliary clock identifier.
///
/// Auxiliary clocks are dynamically configured Linux timekeepers.
/// Each enabled clock can be steered independently of the core
/// timekeeper backing [`CLOCK_REALTIME`], [`CLOCK_MONOTONIC`]
/// and the other system clocks.
///
/// Linux >= 6.17
pub const CLOCK_AUX: crate::ClockID = MAX_CLOCKS;

/// Maximum number of auxiliary clock identifiers.
///
/// Linux defines space for eight auxiliary clocks,
/// but the number actually supported may be lower
/// because of architecture or vDSO constraints.
///
/// Linux >= 6.17
pub const MAX_AUX_CLOCKS: crate::ClockID = 8;

/// Last auxiliary clock identifier.
///
/// Linux >= 6.17
pub const CLOCK_AUX_LAST: crate::ClockID = CLOCK_AUX + MAX_AUX_CLOCKS - 1;

/// 64 bit seconds and nanoseconds time value.
///
/// The `__kernel_timespec` structure exists in the Linux UAPI
/// since Linux 4.18, but it has the same layout as the structures
/// used by the native time binary interfaces of older 64 bit kernels.
///
/// Linux >= 4.18
#[repr(C)]
pub struct __kernel_timespec {
    /// Whole seconds.
    pub tv_sec: i64,

    /// Nanosecond component.
    pub tv_nsec: i64,
}

// Memory mapping definitions.

/// Request no page access permissions.
///
/// Linux >= 2.5.5
pub const PROT_NONE: usize = 0x0;

/// Permit reads.
///
/// Linux >= 2.5.5
pub const PROT_READ: usize = 0x1;

/// Permit writes.
///
/// Linux >= 2.5.5
pub const PROT_WRITE: usize = 0x2;

/// Permit code execution.
///
/// Linux >= 2.5.5
pub const PROT_EXEC: usize = 0x4;

/// Mark pages as usable for atomic memory operations.
///
/// Linux accepts this bit without giving it an additional
/// effect on x86_64 or AArch64.
///
/// Linux >= 2.5.7
pub const PROT_SEM: usize = 0x8;

/// Select shared mapping semantics.
///
/// Linux >= 2.5.5
pub const MAP_SHARED: usize = 0x01;

/// Select private copy-on-write mapping semantics.
///
/// Linux >= 2.5.5
pub const MAP_PRIVATE: usize = 0x02;

/// Select shared mapping semantics and validate non-legacy flags.
///
/// Linux >= 4.15
pub const MAP_SHARED_VALIDATE: usize = 0x03;

/// Select droppable private anonymous mapping semantics.
///
/// Linux >= 6.11
pub const MAP_DROPPABLE: usize = 0x08;

/// Mask that selects the mapping type.
///
/// Linux >= 2.5.5
pub const MAP_TYPE: usize = 0x0f;

/// Request exact placement with destructive overlap replacement.
///
/// Linux >= 2.5.5
pub const MAP_FIXED: usize = 0x10;

/// Do not use the supplied file descriptor as mapping backing.
///
/// Linux >= 2.5.5
pub const MAP_ANONYMOUS: usize = 0x20;

/// Allow the mapping to grow toward lower addresses.
///
/// Linux >= 2.5.5
pub const MAP_GROWSDOWN: usize = 0x0100;

/// Ignored legacy flag that once denied writes to the mapped file.
///
/// Linux >= 2.5.5
pub const MAP_DENYWRITE: usize = 0x0800;

/// Ignored legacy flag that once marked executable mappings.
///
/// Linux >= 2.5.5
pub const MAP_EXECUTABLE: usize = 0x1000;

/// Lock the mapping in memory.
///
/// Linux >= 2.5.37
pub const MAP_LOCKED: usize = 0x2000;

/// Suppress normal swap or commit reservation.
///
/// Linux >= 2.5.5
pub const MAP_NORESERVE: usize = 0x4000;

/// Pre-fault page tables and perform file readahead.
///
/// Linux >= 2.5.46
pub const MAP_POPULATE: usize = 0x008000;

/// Suppress blocking population work.
///
/// Linux >= 2.5.46
pub const MAP_NONBLOCK: usize = 0x010000;

/// Mark the mapping as suitable for a process or thread stack.
///
/// Linux >= 2.6.27
pub const MAP_STACK: usize = 0x020000;

/// Use hugetlb pages.
///
/// Linux >= 2.6.32
pub const MAP_HUGETLB: usize = 0x040000;

/// Request synchronous page faults for a shared file mapping.
///
/// Linux >= 4.15
pub const MAP_SYNC: usize = 0x080000;

/// Place the mapping exactly and reject every overlap.
///
/// Linux >= 4.17
pub const MAP_FIXED_NOREPLACE: usize = 0x100000;

/// Request uninitialized anonymous memory on NOMMU kernels.
///
/// Linux MMU kernels ignore this flag.
///
/// Linux >= 2.6.33
pub const MAP_UNINITIALIZED: usize = 0x04000000;

/// Compatibility value with no effect.
///
/// Linux >= 2.5.5
pub const MAP_FILE: usize = 0;

/// Bit position of the hugetlb page size exponent.
///
/// Linux >= 3.8
pub const MAP_HUGE_SHIFT: usize = 26;

/// Unshifted mask for the hugetlb page size exponent.
///
/// Linux >= 3.8
pub const MAP_HUGE_MASK: usize = 0x3f;

/// Select 16 KiB hugetlb pages.
///
/// Linux >= 5.10
pub const MAP_HUGE_16KB: usize = 14usize << MAP_HUGE_SHIFT;

/// Select 64 KiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_64KB: usize = 16usize << MAP_HUGE_SHIFT;

/// Select 512 KiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_512KB: usize = 19usize << MAP_HUGE_SHIFT;

/// Select 1 MiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_1MB: usize = 20usize << MAP_HUGE_SHIFT;

/// Select 2 MiB hugetlb pages.
///
/// Linux >= 3.8
pub const MAP_HUGE_2MB: usize = 21usize << MAP_HUGE_SHIFT;

/// Select 8 MiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_8MB: usize = 23usize << MAP_HUGE_SHIFT;

/// Select 16 MiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_16MB: usize = 24usize << MAP_HUGE_SHIFT;

/// Select 32 MiB hugetlb pages.
///
/// Linux >= 4.19
pub const MAP_HUGE_32MB: usize = 25usize << MAP_HUGE_SHIFT;

/// Select 256 MiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_256MB: usize = 28usize << MAP_HUGE_SHIFT;

/// Select 512 MiB hugetlb pages.
///
/// Linux >= 4.19
pub const MAP_HUGE_512MB: usize = 29usize << MAP_HUGE_SHIFT;

/// Select 1 GiB hugetlb pages.
///
/// Linux >= 3.8
pub const MAP_HUGE_1GB: usize = 30usize << MAP_HUGE_SHIFT;

/// Select 2 GiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_2GB: usize = 31usize << MAP_HUGE_SHIFT;

/// Select 16 GiB hugetlb pages.
///
/// Linux >= 4.14
pub const MAP_HUGE_16GB: usize = 34usize << MAP_HUGE_SHIFT;

// Epoll definitions.

/// Atomically set close-on-exec on the new epoll file descriptor.
///
/// Has the same value as the target architecture's `O_CLOEXEC`.
/// The exact numeric value is architecture dependent.
///
/// Linux >= 2.6.27
pub const EPOLL_CLOEXEC: i32 = 0o2000000;

/// Available for read operations.
/// Linux >= 2.5.44
pub const EPOLLIN: u32 = 0x0000_0001;

/// Urgent or out-of-band data is available.
/// Linux >= 2.5.44
pub const EPOLLPRI: u32 = 0x0000_0002;

/// Available for write operations.
/// Linux >= 2.5.44
pub const EPOLLOUT: u32 = 0x0000_0004;

/// An error condition occurred on the associated file descriptor.
///
/// Linux reports this event whether or not it was requested.
///
/// Linux >= 2.5.44
pub const EPOLLERR: u32 = 0x0000_0008;

/// A hangup occurred on the associated file descriptor.
///
/// Linux reports this event whether or not it was requested.
///
/// Linux >= 2.5.44
pub const EPOLLHUP: u32 = 0x0000_0010;

/// An invalid polling request occurred.
/// Linux >= 4.16
pub const EPOLLNVAL: u32 = 0x0000_0020;

/// Normal priority data is available for reading.
/// Linux >= 2.5.44
pub const EPOLLRDNORM: u32 = 0x0000_0040;

/// Priority band data is available for reading.
/// Linux >= 2.5.44
pub const EPOLLRDBAND: u32 = 0x0000_0080;

/// Normal priority data can be written.
/// Linux >= 2.5.44
pub const EPOLLWRNORM: u32 = 0x0000_0100;

/// Priority band data can be written.
/// Linux >= 2.5.44
pub const EPOLLWRBAND: u32 = 0x0000_0200;

/// A message event occurred.
/// Linux >= 2.5.44
pub const EPOLLMSG: u32 = 0x0000_0400;

/// The stream peer closed the connection or shut down its writing half.
/// Linux >= 2.6.17
pub const EPOLLRDHUP: u32 = 0x0000_2000;

/// Wakeup generated by `io_uring`.
///
/// Linux describes this as an internal bit
/// and uses it to detect recursion back into
/// the `io_uring` poll handler.
///
/// Linux >= 6.2
pub const EPOLL_URING_WAKE: u32 = 1 << 27;

/// Use exclusive wakeups for the target file descriptor.
/// Linux >= 4.5
pub const EPOLLEXCLUSIVE: u32 = 1 << 28;

/// Request wakeup handling that inhibits system suspend.
///
/// Linux clears this bit from the copied event unless Linux is built
/// with `CONFIG_PM_SLEEP` and the calling task has `CAP_BLOCK_SUSPEND`.
///
/// Linux >= 3.5
pub const EPOLLWAKEUP: u32 = 1 << 29;

/// Disable event reporting after reporting one event.
/// Linux >= 2.6.2
pub const EPOLLONESHOT: u32 = 1 << 30;

/// Use edge-triggered instead of level-triggered notification.
/// Linux >= 2.5.44
pub const EPOLLET: u32 = 1 << 31;

/// Add a file descriptor to an epoll interest set.
/// Linux >= 2.5.44
pub const EPOLL_CTL_ADD: i32 = 1;

/// Remove an item from an epoll interest set.
/// Linux >= 2.5.44
pub const EPOLL_CTL_DEL: i32 = 2;

/// Change the event settings of an existing epoll item.
/// Linux >= 2.5.44
pub const EPOLL_CTL_MOD: i32 = 3;

// Address families. The kernel keeps these in include/linux/socket.h,
// which is not a UAPI header and so are never exported to user space.
// Historically, libraries have simply defined these values themselves.
// They are still part of the Linux system call binary interface.
// No architecture has ever overridden them.

/// Unspecified address family
/// Linux >= 0.96a
pub const AF_UNSPEC: i32 = 0;

/// Unix domain socket
/// Local communication between processes on the same host
/// Linux >= 0.96a
pub const AF_UNIX: i32 = 1;

/// POSIX name for [`AF_UNIX`]
/// Linux >= 2.1.11
pub const AF_LOCAL: i32 = AF_UNIX;

/// Internet protocol, version 4 (IPv4)
/// Linux >= 0.96a
pub const AF_INET: i32 = 2;

/// Amateur radio AX.25
/// Linux >= 0.99.15
pub const AF_AX25: i32 = 3;

/// Novell IPX
/// Linux >= 0.99.15
pub const AF_IPX: i32 = 4;

/// AppleTalk DDP
/// Linux >= 1.1.70
pub const AF_APPLETALK: i32 = 5;

/// Amateur radio NET/ROM
/// Linux >= 1.3.0
pub const AF_NETROM: i32 = 6;

/// Multiprotocol bridge
/// Linux >= 1.3.0
pub const AF_BRIDGE: i32 = 7;

/// ATM permanent virtual circuits
/// Named `AF_AAL5` until Linux 2.1.99
/// Linux >= 2.1.99
pub const AF_ATMPVC: i32 = 8;

/// Reserved for the X.25 project
/// Linux >= 1.3.0
pub const AF_X25: i32 = 9;

/// Internet protocol, version 6 (IPv6)
/// Linux >= 1.3.21
pub const AF_INET6: i32 = 10;

/// Amateur radio X.25 PLP
/// Linux >= 2.1.9
pub const AF_ROSE: i32 = 11;

/// Reserved for the DECnet project
/// Spelled AF_DECNET until Linux 2.1.43
/// Linux >= 2.1.43
pub const AF_DECnet: i32 = 12;

/// Reserved for the 802.2 LLC project
/// Linux >= 2.1.11
pub const AF_NETBEUI: i32 = 13;

/// Security callback pseudo address family
/// Linux >= 2.1.30
pub const AF_SECURITY: i32 = 14;

/// PF_KEY key management API
/// Linux >= 2.2.11
pub const AF_KEY: i32 = 15;

/// Kernel to user space communication link
/// Linux >= 2.1.68
pub const AF_NETLINK: i32 = 16;

/// Alias of [`AF_NETLINK`] that emulates 4.4BSD
/// Linux >= 2.1.68
pub const AF_ROUTE: i32 = AF_NETLINK;

/// Device level packet interface
/// Linux >= 2.1.68
pub const AF_PACKET: i32 = 17;

/// Ash
/// Linux >= 2.1.90
pub const AF_ASH: i32 = 18;

/// Acorn Econet
/// Linux >= 2.1.96
pub const AF_ECONET: i32 = 19;

/// ATM switched virtual circuits
/// Linux >= 2.1.99
pub const AF_ATMSVC: i32 = 20;

/// Reliable datagram sockets
/// Linux >= 2.6.30
pub const AF_RDS: i32 = 21;

/// Linux SNA project
/// Linux >= 2.1.102
pub const AF_SNA: i32 = 22;

/// IrDA sockets
/// Linux >= 2.1.132
pub const AF_IRDA: i32 = 23;

/// PPP over X sockets
/// Linux >= 2.3.99-pre7
pub const AF_PPPOX: i32 = 24;

/// Wanpipe API sockets
/// Linux >= 2.4.4
pub const AF_WANPIPE: i32 = 25;

/// Linux LLC
/// Linux >= 2.4.17
pub const AF_LLC: i32 = 26;

/// Native InfiniBand address
/// Linux >= 3.11
pub const AF_IB: i32 = 27;

/// Multiprotocol label switching
/// Linux >= 4.1
pub const AF_MPLS: i32 = 28;

/// Controller area network
/// Linux >= 2.6.25
pub const AF_CAN: i32 = 29;

/// TIPC sockets
/// Linux >= 2.6.16
pub const AF_TIPC: i32 = 30;

/// Bluetooth sockets
/// Linux >= 2.4.6
pub const AF_BLUETOOTH: i32 = 31;

/// IUCV sockets
/// Linux >= 2.6.21
pub const AF_IUCV: i32 = 32;

/// RxRPC sockets
/// Linux >= 2.6.22
pub const AF_RXRPC: i32 = 33;

/// mISDN sockets
/// Linux >= 2.6.27
pub const AF_ISDN: i32 = 34;

/// Phonet sockets
/// Linux >= 2.6.28
pub const AF_PHONET: i32 = 35;

/// IEEE 802.15.4 sockets
/// Linux >= 2.6.31
pub const AF_IEEE802154: i32 = 36;

/// CAIF sockets
/// Linux >= 2.6.35
pub const AF_CAIF: i32 = 37;

/// Kernel crypto algorithm sockets
/// Linux >= 2.6.38
pub const AF_ALG: i32 = 38;

/// Near field communication sockets
/// Linux >= 3.1
pub const AF_NFC: i32 = 39;

/// Virtual machine sockets
/// Linux >= 3.9
pub const AF_VSOCK: i32 = 40;

/// Kernel connection multiplexor
/// Linux >= 4.6
pub const AF_KCM: i32 = 41;

/// Qualcomm IPC router
/// Linux >= 4.7
pub const AF_QIPCRTR: i32 = 42;

/// Shared memory communication sockets
/// Reserved for the protocol family
/// that reuses the [`AF_INET`] addresses
/// Linux >= 4.11
pub const AF_SMC: i32 = 43;

/// Express data path sockets
/// Linux >= 4.18
pub const AF_XDP: i32 = 44;

/// Management component transport protocol
/// Linux >= 5.15
pub const AF_MCTP: i32 = 45;

/// One past the highest assigned address family:
/// a moving bound that rises as families are added
/// Linux >= 5.15
pub const AF_MAX: i32 = 46;

// Protocol families. Berkeley sockets meant to address a protocol family
// with a family of addresses, so every `AF_` has a matching `PF_`.
// Linux never distinguished them.

/// Alias of [`AF_UNSPEC`]
/// Linux >= 1.1.23
pub const PF_UNSPEC: i32 = AF_UNSPEC;

/// Alias of [`AF_UNIX`]
/// Linux >= 0.96a
pub const PF_UNIX: i32 = AF_UNIX;

/// Alias of [`AF_LOCAL`]
/// Linux >= 2.1.11
pub const PF_LOCAL: i32 = AF_LOCAL;

/// Alias of [`AF_INET`]
/// Linux >= 0.96a
pub const PF_INET: i32 = AF_INET;

/// Alias of [`AF_AX25`]
/// Linux >= 0.99.15
pub const PF_AX25: i32 = AF_AX25;

/// Alias of [`AF_IPX`]
/// Linux >= 0.99.15
pub const PF_IPX: i32 = AF_IPX;

/// Alias of [`AF_APPLETALK`]
/// Linux >= 1.1.70
pub const PF_APPLETALK: i32 = AF_APPLETALK;

/// Alias of [`AF_NETROM`]
/// Linux >= 1.3.0
pub const PF_NETROM: i32 = AF_NETROM;

/// Alias of [`AF_BRIDGE`]
/// Linux >= 1.3.0
pub const PF_BRIDGE: i32 = AF_BRIDGE;

/// Alias of [`AF_ATMPVC`]
/// Linux >= 2.1.99
pub const PF_ATMPVC: i32 = AF_ATMPVC;

/// Alias of [`AF_X25`]
/// Linux >= 1.3.0
pub const PF_X25: i32 = AF_X25;

/// Alias of [`AF_INET6`]
/// Linux >= 1.3.21
pub const PF_INET6: i32 = AF_INET6;

/// Alias of [`AF_ROSE`]
/// Linux >= 2.1.22
pub const PF_ROSE: i32 = AF_ROSE;

/// Alias of [`AF_DECnet`]
/// Linux >= 2.1.43
pub const PF_DECnet: i32 = AF_DECnet;

/// Alias of [`AF_NETBEUI`]
/// Linux >= 2.1.11
pub const PF_NETBEUI: i32 = AF_NETBEUI;

/// Alias of [`AF_SECURITY`]
/// Linux >= 2.1.30
pub const PF_SECURITY: i32 = AF_SECURITY;

/// Alias of [`AF_KEY`]
/// Reserved until Linux 2.2.11
/// Linux >= 2.2.11
pub const PF_KEY: i32 = AF_KEY;

/// Alias of [`AF_NETLINK`]
/// Linux >= 2.1.68
pub const PF_NETLINK: i32 = AF_NETLINK;

/// Alias of [`AF_ROUTE`]
/// Linux >= 2.1.68
pub const PF_ROUTE: i32 = AF_ROUTE;

/// Alias of [`AF_PACKET`]
/// Linux >= 2.1.68
pub const PF_PACKET: i32 = AF_PACKET;

/// Alias of [`AF_ASH`]
/// Linux >= 2.1.90
pub const PF_ASH: i32 = AF_ASH;

/// Alias of [`AF_ECONET`]
/// Linux >= 2.1.112
pub const PF_ECONET: i32 = AF_ECONET;

/// Alias of [`AF_ATMSVC`]
/// Linux >= 2.1.99
pub const PF_ATMSVC: i32 = AF_ATMSVC;

/// Alias of [`AF_RDS`]
/// Linux >= 2.6.30
pub const PF_RDS: i32 = AF_RDS;

/// Alias of [`AF_SNA`]
/// Linux >= 2.1.102
pub const PF_SNA: i32 = AF_SNA;

/// Alias of [`AF_IRDA`]
/// Linux >= 2.1.132
pub const PF_IRDA: i32 = AF_IRDA;

/// Alias of [`AF_PPPOX`]
/// Linux >= 2.3.99-pre7
pub const PF_PPPOX: i32 = AF_PPPOX;

/// Alias of [`AF_WANPIPE`]
/// Linux >= 2.4.4
pub const PF_WANPIPE: i32 = AF_WANPIPE;

/// Alias of [`AF_LLC`]
/// Linux >= 2.4.17
pub const PF_LLC: i32 = AF_LLC;

/// Alias of [`AF_IB`]
/// Linux >= 3.11
pub const PF_IB: i32 = AF_IB;

/// Alias of [`AF_MPLS`]
/// Linux >= 4.1
pub const PF_MPLS: i32 = AF_MPLS;

/// Alias of [`AF_CAN`]
/// Linux >= 2.6.25
pub const PF_CAN: i32 = AF_CAN;

/// Alias of [`AF_TIPC`]
/// Linux >= 2.6.16
pub const PF_TIPC: i32 = AF_TIPC;

/// Alias of [`AF_BLUETOOTH`]
/// Linux >= 2.4.6
pub const PF_BLUETOOTH: i32 = AF_BLUETOOTH;

/// Alias of [`AF_IUCV`]
/// Linux >= 2.6.21
pub const PF_IUCV: i32 = AF_IUCV;

/// Alias of [`AF_RXRPC`]
/// Linux >= 2.6.22
pub const PF_RXRPC: i32 = AF_RXRPC;

/// Alias of [`AF_ISDN`]
/// Linux >= 2.6.27
pub const PF_ISDN: i32 = AF_ISDN;

/// Alias of [`AF_PHONET`]
/// Linux >= 2.6.28
pub const PF_PHONET: i32 = AF_PHONET;

/// Alias of [`AF_IEEE802154`]
/// Linux >= 2.6.31
pub const PF_IEEE802154: i32 = AF_IEEE802154;

/// Alias of [`AF_CAIF`]
/// Linux >= 2.6.35
pub const PF_CAIF: i32 = AF_CAIF;

/// Alias of [`AF_ALG`]
/// Linux >= 2.6.38
pub const PF_ALG: i32 = AF_ALG;

/// Alias of [`AF_NFC`]
/// Linux >= 3.1
pub const PF_NFC: i32 = AF_NFC;

/// Alias of [`AF_VSOCK`]
/// Linux >= 3.9
pub const PF_VSOCK: i32 = AF_VSOCK;

/// Alias of [`AF_KCM`]
/// Linux >= 4.6
pub const PF_KCM: i32 = AF_KCM;

/// Alias of [`AF_QIPCRTR`]
/// Linux >= 4.7
pub const PF_QIPCRTR: i32 = AF_QIPCRTR;

/// Alias of [`AF_SMC`]
/// Linux >= 4.11
pub const PF_SMC: i32 = AF_SMC;

/// Alias of [`AF_XDP`]
/// Linux >= 4.18
pub const PF_XDP: i32 = AF_XDP;

/// Alias of [`AF_MCTP`]
/// Linux >= 5.15
pub const PF_MCTP: i32 = AF_MCTP;

/// Alias of [`AF_MAX`]
/// Linux >= 5.15
pub const PF_MAX: i32 = AF_MAX;

// File access modes and flags for the open system calls.

/// Mask of the file access mode bits.
/// Linux >= 0.01
pub const O_ACCMODE: i32 = 3;

/// Open for reading only.
/// Linux >= 0.01
pub const O_RDONLY: i32 = 0;

/// Open for writing only.
/// Linux >= 0.01
pub const O_WRONLY: i32 = 1;

/// Open for reading and writing.
/// Linux >= 0.01
pub const O_RDWR: i32 = 2;

/// Create a regular file if it does not exist.
/// Linux >= 0.01
pub const O_CREAT: i32 = 1 << 6;

/// With [`O_CREAT`], fail if the file already exists.
/// With `O_TMPFILE`, prevent the file from being linked into a directory.
/// Linux >= 0.01
pub const O_EXCL: i32 = 1 << 7;

/// Do not acquire the opened terminal as the controlling terminal.
/// The bit was defined but unimplemented in Linux 0.01.
pub const O_NOCTTY: i32 = 1 << 8;

/// Truncate an existing regular file to zero bytes.
/// Linux >= 0.01
pub const O_TRUNC: i32 = 1 << 9;

/// Position each write at the end of the file.
/// Linux >= 0.01
pub const O_APPEND: i32 = 1 << 10;

/// Request nonblocking I/O on file types that support it.
/// Ordinary regular file I/O can still block.
/// The bit was defined but unimplemented in Linux 0.01.
pub const O_NONBLOCK: i32 = 1 << 11;

/// Alias of [`O_NONBLOCK`].
/// Linux >= 0.01
pub const O_NDELAY: i32 = O_NONBLOCK;

/// Synchronize each write and the metadata needed to retrieve its data.
/// Linux >= 2.6.33
pub const O_DSYNC: i32 = 1 << 12;

/// File status flag for signal-driven I/O.
/// Linux >= 1.1.13
pub const FASYNC: i32 = 1 << 13;

// O_DIRECT, O_LARGEFILE, O_DIRECTORY and O_NOFOLLOW use bits 14
// through 17 in a different order on x86_64 and AArch64.

/// Suppress updates to the file's last access time on reads.
/// Linux >= 2.6.8
pub const O_NOATIME: i32 = 1 << 18;

/// Set close-on-exec on the new file descriptor.
/// Linux >= 2.6.23
pub const O_CLOEXEC: i32 = 1 << 19;

/// Additional bit used by [`O_SYNC`] to request full synchronization.
/// Linux >= 2.6.33
pub const __O_SYNC: i32 = 1 << 20;

/// Synchronize each write and all associated file metadata.
/// Linux >= 2.6.33
pub const O_SYNC: i32 = __O_SYNC | O_DSYNC;

/// Obtain a reference to the path without opening the file for I/O.
/// Linux >= 2.6.39
pub const O_PATH: i32 = 1 << 21;

/// Combined with the architecture's `O_DIRECTORY` to form `O_TMPFILE`.
/// Linux >= 3.11
pub const __O_TMPFILE: i32 = 1 << 22;

/// Allow an empty path to refer to the file selected by the descriptor.
/// Linux >= 7.2
pub const O_EMPTYPATH: i32 = 1 << 26;

/// Resolve a relative path from the calling process's working directory.
/// Linux >= 2.6.16
pub const AT_FDCWD: i32 = -100;

/// Remove an empty directory with
/// [`unlinkat`](crate::system_calls::unlinkat).
/// Linux >= 2.6.16
pub const AT_REMOVEDIR: i32 = 0x200;

/// Fail if the destination of
/// [`renameat2`](crate::system_calls::renameat2)
/// already exists.
/// Linux >= 3.15
pub const RENAME_NOREPLACE: u32 = 1 << 0;

/// Atomically exchange two existing directory entries with
/// [`renameat2`](crate::system_calls::renameat2).
/// Linux >= 3.15
pub const RENAME_EXCHANGE: u32 = 1 << 1;

/// Leave a whiteout at the old name when moving a file with
/// [`renameat2`](crate::system_calls::renameat2).
/// Linux >= 3.18
pub const RENAME_WHITEOUT: u32 = 1 << 2;

/// Give the calling thread a private file descriptor table
/// with [`close_range`](crate::system_calls::close_range).
/// Linux >= 5.9
pub const CLOSE_RANGE_UNSHARE: u32 = 1 << 1;

/// Mark the descriptors selected by
/// [`close_range`](crate::system_calls::close_range)
/// close-on-exec.
/// Linux >= 5.11
pub const CLOSE_RANGE_CLOEXEC: u32 = 1 << 2;

/// Select the descriptors outside the range passed to
/// [`close_range`](crate::system_calls::close_range).
/// Linux >= 7.4
pub const CLOSE_RANGE_EXCEPT: u32 = 1 << 3;

/// Restrict [`close_range`](crate::system_calls::close_range)
/// to descriptors already marked close-on-exec.
/// Linux >= 7.4
pub const CLOSE_RANGE_CLOEXEC_ONLY: u32 = 1 << 4;

/// Seek relative to the start of a file.
/// Linux >= 0.01
pub const SEEK_SET: u32 = 0;

/// Seek relative to the current file offset.
/// Linux >= 0.01
pub const SEEK_CUR: u32 = 1;

/// Seek relative to the end of a file.
/// Linux >= 0.01
pub const SEEK_END: u32 = 2;

/// Seek to the first byte of data at or after the supplied offset.
/// Linux >= 3.1
pub const SEEK_DATA: u32 = 3;

/// Seek to the first hole at or after the supplied offset.
/// Linux >= 3.1
pub const SEEK_HOLE: u32 = 4;

/// Largest value of `whence` recognized by Linux.
/// An alias of [`SEEK_HOLE`].
/// Linux >= 3.1
pub const SEEK_MAX: u32 = SEEK_HOLE;

/// Allow [`getrandom`](crate::system_calls::getrandom)
/// to return bytes before the random number generator
/// has initialized. Incompatible with [`GRND_RANDOM`].
/// Linux >= 5.6
pub const GRND_INSECURE: u32 = 0x0004;

/// Legacy [`getrandom`](crate::system_calls::getrandom)
/// flag. Has no effect on the source of random bytes.
/// Incompatible with [`GRND_INSECURE`].
/// Linux >= 3.17
pub const GRND_RANDOM: u32 = 0x0002;

/// Make [`getrandom`](crate::system_calls::getrandom)
/// return [`-EAGAIN`](crate::Errno::EAGAIN) instead of
/// waiting for the random number generator to initialize.
/// Linux >= 3.17
pub const GRND_NONBLOCK: u32 = 0x0001;

// Socket types. The kernel keeps these definitions in include/linux/net.h,
// which is not a UAPI header and so are never exported to user space.
// Historically, libraries have simply defined these values themselves.
// They are still part of the Linux system call binary interface.
// The definitions are guarded by ARCH_HAS_SOCKET_TYPES.
// Only MIPS defines that and renumbers the socket types.
// The generic definitions below date back to fhe first release.
// The original numbering had SOCK_SEQPACKET = 3 and SOCK_RAW = 4.
// They were renumbered to the Berkeley assignment around version 0.98.

/// Sequenced, reliable, two-way, connection-based byte stream
/// Linux >= 0.96a
pub const SOCK_STREAM: i32 = 1;

/// Connectionless, unreliable datagrams of fixed maximum length
/// Linux >= 0.96a
pub const SOCK_DGRAM: i32 = 2;

/// Raw access to the protocol below the transport layer
/// Linux >= 0.99
pub const SOCK_RAW: i32 = 3;

/// Reliably delivered datagrams that may arrive out of order
/// Linux >= 0.99
pub const SOCK_RDM: i32 = 4;

/// Sequenced, reliable, two-way, connection-based datagrams
/// Linux >= 0.99
pub const SOCK_SEQPACKET: i32 = 5;

/// Datagram congestion control protocol
/// Retired in Linux 6.16 but the constant remains
/// On Linux >= 6.16 creating such a socket fails
/// with ESOCKTNOSUPPORT
/// Linux >= 2.6.14
pub const SOCK_DCCP: i32 = 6;

/// Obsolete Linux specific way of receiving raw packets
/// Use [`AF_PACKET`]
/// Linux >= 0.99
pub const SOCK_PACKET: i32 = 10;

/// One past the highest assigned socket type
/// Linux >= 2.4.6
pub const SOCK_MAX: i32 = SOCK_PACKET + 1;

/// The bits of the type argument that hold the socket type
/// rather than the flags that can be combined into it
/// Linux >= 2.6.27
pub const SOCK_TYPE_MASK: i32 = 0xF;

// Socket flags, combined via bitwise OR into the type argument
// of the `socket`, `socketpair` and `accept4` system calls.
// Derived from their corresponding open flags, so an architecture
// that redefines those also redefines the socket flags.
// The alpha and parisc architectures both override SOCK_NONBLOCK
// to avoid a collision with the socket type bits, and sparc, alpha
// and parisc all override O_CLOEXEC.

/// Atomically set new socket file descriptor close-on-exec
/// Linux >= 2.6.27
pub const SOCK_CLOEXEC: i32 = 0o2000000;

/// Atomically set new socket file descriptor non-blocking
/// Linux >= 2.6.27
pub const SOCK_NONBLOCK: i32 = 0o0004000;

// Message flags passed to or returned by socket send and receive system calls.

/// Request or report urgent or out-of-band data.
///
/// Protocol support and exact semantics vary.
///
/// Linux >= 0.97.1
pub const MSG_OOB: i32 = 0x0001;

/// Request observing selected receive data without consuming it.
///
/// Protocol and flag-combination semantics vary.
///
/// Linux >= 0.97.1
pub const MSG_PEEK: i32 = 0x0002;

/// Report truncation or request protocol-specific receive behavior.
///
/// Receive protocols may set this bit in output message flags
/// when a message was truncated. As an input flag, supported
/// message protocols may return the full message length even when
/// only a prefix fits in the supplied output region. Other protocols
/// give it different semantics: ordinary TCP may count and discard
/// bytes without copying them to the output region.
///
/// Linux >= 2.1.15
pub const MSG_TRUNC: i32 = 0x0020;

/// Request non-blocking behavior for this operation.
///
/// Unlike `O_NONBLOCK`, this flag applies only to the individual call.
///
/// Linux >= 2.1.15
pub const MSG_DONTWAIT: i32 = 0x0040;

/// Request waiting for the full receive length.
///
/// Signals, errors, shutdown, record boundaries,
/// and protocol rules may still produce a shorter
/// successful result.
///
/// Linux >= 2.1.15
pub const MSG_WAITALL: i32 = 0x0100;

/// Select or report the socket's asynchronous error queue.
///
/// Extended error records are ordinarily returned through ancillary data.
///
/// Linux >= 2.1.91
pub const MSG_ERRQUEUE: i32 = 0x2000;

/// Do not generate `SIGPIPE` when a connection-oriented socket send
/// finishes with `EPIPE`.
///
/// The send operation still fails with `EPIPE`.
///
/// Linux >= 2.2
pub const MSG_NOSIGNAL: i32 = 0x4000;

// Socket option levels and names. These are the generic Linux UAPI
// assignments. Architecture modules override them when an architecture
// uses different socket option numbers.

/// Select the generic socket layer for socket options.
///
/// Other levels select protocol specific option namespaces.
///
/// Linux >= 0.97
pub const SOL_SOCKET: i32 = 1;

/// Allow reuse of local addresses as defined by the socket protocol.
/// Linux >= 0.97
pub const SO_REUSEADDR: i32 = 2;

/// Read and clear the socket's pending error.
///
/// When read with [`SOL_SOCKET`], Linux returns an integer error number.
/// It clears the socket's pending error while reading it. If there is
/// no pending error, it reads and clears the soft error instead.
/// Zero means that neither error is present.
///
/// Linux >= 0.97
pub const SO_ERROR: i32 = 4;

/// Select the receiving direction for `shutdown`.
/// Linux >= 2.5.5 on x86_64; Linux >= 3.7 on AArch64
pub const SHUT_RD: i32 = 0;

/// Select the sending direction for `shutdown`.
/// Linux >= 2.5.5 on x86_64; Linux >= 3.7 on AArch64
pub const SHUT_WR: i32 = 1;

/// Select both communication directions for `shutdown`.
/// Linux >= 2.5.5 on x86_64; Linux >= 3.7 on AArch64
pub const SHUT_RDWR: i32 = 2;

// Error numbers. The kernel returns these negated in the result register.
// Most but not all are the generic Linux UAPI assignments. Architecture
// modules override them when an architecture uses different error numbers.
// Several Linux architectures use different assignments. Additionally,
// some internal Linux error numbers, such as ETOOSMALL, were deliberately
// exposed to userspace but not included in the Linux UAPI.

/// Operation not permitted
/// Linux >= 0.01
pub const EPERM: u16 = 1;

/// No such file or directory
/// Linux >= 0.01
pub const ENOENT: u16 = 2;

/// No such process
/// Linux >= 0.01
pub const ESRCH: u16 = 3;

/// Interrupted system call
/// Linux >= 0.01
pub const EINTR: u16 = 4;

/// Input or output error
/// Linux >= 0.01
pub const EIO: u16 = 5;

/// No such device or address
/// Linux >= 0.01
pub const ENXIO: u16 = 6;

/// Argument list too long
/// Linux >= 0.01
pub const E2BIG: u16 = 7;

/// Executable format error
/// Linux >= 0.01
pub const ENOEXEC: u16 = 8;

/// Invalid file descriptor
/// Linux >= 0.01
pub const EBADF: u16 = 9;

/// No child processes
/// Linux >= 0.01
pub const ECHILD: u16 = 10;

/// Resource temporarily unavailable
/// The operation would block
/// Linux >= 0.01
pub const EAGAIN: u16 = 11;

/// Out of memory
/// Linux >= 0.01
pub const ENOMEM: u16 = 12;

/// Permission denied
/// Linux >= 0.01
pub const EACCES: u16 = 13;

/// Invalid address
/// Linux >= 0.01
pub const EFAULT: u16 = 14;

/// Block device required
/// Linux >= 0.01
pub const ENOTBLK: u16 = 15;

/// Device or resource busy
/// Linux >= 0.01
pub const EBUSY: u16 = 16;

/// File exists
/// Linux >= 0.01
pub const EEXIST: u16 = 17;

/// Cross device link
/// Linux >= 0.01
pub const EXDEV: u16 = 18;

/// No such device
/// Linux >= 0.01
pub const ENODEV: u16 = 19;

/// Not a directory
/// Linux >= 0.01
pub const ENOTDIR: u16 = 20;

/// Is a directory
/// Linux >= 0.01
pub const EISDIR: u16 = 21;

/// Invalid argument
/// Linux >= 0.01
pub const EINVAL: u16 = 22;

/// Too many open files in the system
/// Linux >= 0.01
pub const ENFILE: u16 = 23;

/// Too many open files in the process
/// Linux >= 0.01
pub const EMFILE: u16 = 24;

/// Inappropriate ioctl for device
/// Linux >= 0.01
pub const ENOTTY: u16 = 25;

/// Text file busy
/// Linux >= 0.01
pub const ETXTBSY: u16 = 26;

/// File too large
/// Linux >= 0.01
pub const EFBIG: u16 = 27;

/// No space left on device
/// Linux >= 0.01
pub const ENOSPC: u16 = 28;

/// Illegal seek
/// Linux >= 0.01
pub const ESPIPE: u16 = 29;

/// Read only file system
/// Linux >= 0.01
pub const EROFS: u16 = 30;

/// Too many links
/// Linux >= 0.01
pub const EMLINK: u16 = 31;

/// Broken pipe
/// Linux >= 0.01
pub const EPIPE: u16 = 32;

/// Numerical argument out of domain
/// Linux >= 0.01
pub const EDOM: u16 = 33;

/// Numerical result out of range
/// Linux >= 0.01
pub const ERANGE: u16 = 34;

/// Resource deadlock would occur
/// Linux >= 2.6.12
pub const EDEADLK: u16 = 35;

/// File name too long
/// Linux >= 2.6.12
pub const ENAMETOOLONG: u16 = 36;

/// No record locks available
/// Linux >= 2.6.12
pub const ENOLCK: u16 = 37;

/// Invalid system call number
/// Linux >= 2.6.12
pub const ENOSYS: u16 = 38;

/// Directory not empty
/// Linux >= 2.6.12
pub const ENOTEMPTY: u16 = 39;

/// Too many symbolic links encountered
/// Linux >= 2.6.12
pub const ELOOP: u16 = 40;

/// Operation would block
/// Alias of [`EAGAIN`]
/// Linux >= 2.6.12
pub const EWOULDBLOCK: u16 = EAGAIN;

/// No message of desired type
/// Linux >= 2.6.12
pub const ENOMSG: u16 = 42;

/// Identifier removed
/// Linux >= 2.6.12
pub const EIDRM: u16 = 43;

/// Channel number out of range
/// Linux >= 2.6.12
pub const ECHRNG: u16 = 44;

/// Level 2 not synchronized
/// Linux >= 2.6.12
pub const EL2NSYNC: u16 = 45;

/// Level 3 halted
/// Linux >= 2.6.12
pub const EL3HLT: u16 = 46;

/// Level 3 reset
/// Linux >= 2.6.12
pub const EL3RST: u16 = 47;

/// Link number out of range
/// Linux >= 2.6.12
pub const ELNRNG: u16 = 48;

/// Protocol driver not attached
/// Linux >= 2.6.12
pub const EUNATCH: u16 = 49;

/// No CSI structure available
/// Linux >= 2.6.12
pub const ENOCSI: u16 = 50;

/// Level 2 halted
/// Linux >= 2.6.12
pub const EL2HLT: u16 = 51;

/// Invalid exchange
/// Linux >= 2.6.12
pub const EBADE: u16 = 52;

/// Invalid request descriptor
/// Linux >= 2.6.12
pub const EBADR: u16 = 53;

/// Exchange full
/// Linux >= 2.6.12
pub const EXFULL: u16 = 54;

/// No anode
/// Linux >= 2.6.12
pub const ENOANO: u16 = 55;

/// Invalid request code
/// Linux >= 2.6.12
pub const EBADRQC: u16 = 56;

/// Invalid slot
/// Linux >= 2.6.12
pub const EBADSLT: u16 = 57;

/// Resource deadlock would occur
/// Alias of [`EDEADLK`]
/// Linux >= 2.6.12
pub const EDEADLOCK: u16 = EDEADLK;

/// Invalid font file format
/// Linux >= 2.6.12
pub const EBFONT: u16 = 59;

/// Device not a stream
/// Linux >= 2.6.12
pub const ENOSTR: u16 = 60;

/// No data available
/// Linux >= 2.6.12
pub const ENODATA: u16 = 61;

/// Timer expired
/// Linux >= 2.6.12
pub const ETIME: u16 = 62;

/// Out of streams resources
/// Linux >= 2.6.12
pub const ENOSR: u16 = 63;

/// Machine is not on the network
/// Linux >= 2.6.12
pub const ENONET: u16 = 64;

/// Package not installed
/// Linux >= 2.6.12
pub const ENOPKG: u16 = 65;

/// Object is remote
/// Linux >= 2.6.12
pub const EREMOTE: u16 = 66;

/// Link has been severed
/// Linux >= 2.6.12
pub const ENOLINK: u16 = 67;

/// Advertise error
/// Linux >= 2.6.12
pub const EADV: u16 = 68;

/// Srmount error
/// Linux >= 2.6.12
pub const ESRMNT: u16 = 69;

/// Communication error on send
/// Linux >= 2.6.12
pub const ECOMM: u16 = 70;

/// Protocol error
/// Linux >= 2.6.12
pub const EPROTO: u16 = 71;

/// Multihop attempted
/// Linux >= 2.6.12
pub const EMULTIHOP: u16 = 72;

/// RFS specific error
/// Linux >= 2.6.12
pub const EDOTDOT: u16 = 73;

/// Not a data message
/// Linux >= 2.6.12
pub const EBADMSG: u16 = 74;

/// Invalid CRC detected
/// Alias of [`EBADMSG`]
/// Linux >= 7.0-rc1
pub const EFSBADCRC: u16 = EBADMSG;

/// Value too large for defined data type
/// Linux >= 2.6.12
pub const EOVERFLOW: u16 = 75;

/// Name not unique on network
/// Linux >= 2.6.12
pub const ENOTUNIQ: u16 = 76;

/// File descriptor in invalid state
/// Linux >= 2.6.12
pub const EBADFD: u16 = 77;

/// Remote address changed
/// Linux >= 2.6.12
pub const EREMCHG: u16 = 78;

/// Cannot access a needed shared library
/// Linux >= 2.6.12
pub const ELIBACC: u16 = 79;

/// Accessing a corrupted shared library
/// Linux >= 2.6.12
pub const ELIBBAD: u16 = 80;

/// `.lib` section in a.out corrupted
/// Linux >= 2.6.12
pub const ELIBSCN: u16 = 81;

/// Attempting to link in too many shared libraries
/// Linux >= 2.6.12
pub const ELIBMAX: u16 = 82;

/// Cannot execute a shared library directly
/// Linux >= 2.6.12
pub const ELIBEXEC: u16 = 83;

/// Illegal byte sequence
/// Linux >= 2.6.12
pub const EILSEQ: u16 = 84;

/// Interrupted system call should be restarted
/// Linux >= 2.6.12
pub const ERESTART: u16 = 85;

/// Streams pipe error
/// Linux >= 2.6.12
pub const ESTRPIPE: u16 = 86;

/// Too many users
/// Linux >= 2.6.12
pub const EUSERS: u16 = 87;

/// Socket operation on non-socket
/// Linux >= 2.6.12
pub const ENOTSOCK: u16 = 88;

/// Destination address required
/// Linux >= 2.6.12
pub const EDESTADDRREQ: u16 = 89;

/// Message too long
/// Linux >= 2.6.12
pub const EMSGSIZE: u16 = 90;

/// Protocol wrong type for socket
/// Linux >= 2.6.12
pub const EPROTOTYPE: u16 = 91;

/// Protocol not available
/// Linux >= 2.6.12
pub const ENOPROTOOPT: u16 = 92;

/// Protocol not supported
/// Linux >= 2.6.12
pub const EPROTONOSUPPORT: u16 = 93;

/// Socket type not supported
/// Linux >= 2.6.12
pub const ESOCKTNOSUPPORT: u16 = 94;

/// Operation not supported on transport endpoint
/// Linux >= 2.6.12
pub const EOPNOTSUPP: u16 = 95;

/// Protocol family not supported
/// Linux >= 2.6.12
pub const EPFNOSUPPORT: u16 = 96;

/// Address family not supported by protocol
/// Linux >= 2.6.12
pub const EAFNOSUPPORT: u16 = 97;

/// Address already in use
/// Linux >= 2.6.12
pub const EADDRINUSE: u16 = 98;

/// Cannot assign requested address
/// Linux >= 2.6.12
pub const EADDRNOTAVAIL: u16 = 99;

/// Network is down
/// Linux >= 2.6.12
pub const ENETDOWN: u16 = 100;

/// Network is unreachable
/// Linux >= 2.6.12
pub const ENETUNREACH: u16 = 101;

/// Network dropped connection because of reset
/// Linux >= 2.6.12
pub const ENETRESET: u16 = 102;

/// Software caused connection abort
/// Linux >= 2.6.12
pub const ECONNABORTED: u16 = 103;

/// Connection reset by peer
/// Linux >= 2.6.12
pub const ECONNRESET: u16 = 104;

/// No buffer space available
/// Linux >= 2.6.12
pub const ENOBUFS: u16 = 105;

/// Transport endpoint is already connected
/// Linux >= 2.6.12
pub const EISCONN: u16 = 106;

/// Transport endpoint is not connected
/// Linux >= 2.6.12
pub const ENOTCONN: u16 = 107;

/// Cannot send after transport endpoint shutdown
/// Linux >= 2.6.12
pub const ESHUTDOWN: u16 = 108;

/// Too many references: cannot splice
/// Linux >= 2.6.12
pub const ETOOMANYREFS: u16 = 109;

/// Connection timed out
/// Linux >= 2.6.12
pub const ETIMEDOUT: u16 = 110;

/// Connection refused
/// Linux >= 2.6.12
pub const ECONNREFUSED: u16 = 111;

/// Host is down
/// Linux >= 2.6.12
pub const EHOSTDOWN: u16 = 112;

/// No route to host
/// Linux >= 2.6.12
pub const EHOSTUNREACH: u16 = 113;

/// Operation already in progress
/// Linux >= 2.6.12
pub const EALREADY: u16 = 114;

/// Operation now in progress
/// Linux >= 2.6.12
pub const EINPROGRESS: u16 = 115;

/// Stale file handle
/// Linux >= 2.6.12
pub const ESTALE: u16 = 116;

/// Structure needs cleaning
/// Linux >= 2.6.12
pub const EUCLEAN: u16 = 117;

/// File system is corrupted
/// Alias of [`EUCLEAN`]
/// Linux >= 7.0-rc1
pub const EFSCORRUPTED: u16 = EUCLEAN;

/// Not a XENIX named type file
/// Linux >= 2.6.12
pub const ENOTNAM: u16 = 118;

/// No XENIX semaphores available
/// Linux >= 2.6.12
pub const ENAVAIL: u16 = 119;

/// Is a named type file
/// Linux >= 2.6.12
pub const EISNAM: u16 = 120;

/// Remote I/O error
/// Linux >= 2.6.12
pub const EREMOTEIO: u16 = 121;

/// Quota exceeded
/// Linux >= 2.6.12
pub const EDQUOT: u16 = 122;

/// No medium found
/// Linux >= 2.6.12
pub const ENOMEDIUM: u16 = 123;

/// Wrong medium type
/// Linux >= 2.6.12
pub const EMEDIUMTYPE: u16 = 124;

/// Operation canceled
/// Linux >= 2.6.12
pub const ECANCELED: u16 = 125;

/// Required key not available
/// Linux >= 2.6.12
pub const ENOKEY: u16 = 126;

/// Key has expired
/// Linux >= 2.6.12
pub const EKEYEXPIRED: u16 = 127;

/// Key has been revoked
/// Linux >= 2.6.12
pub const EKEYREVOKED: u16 = 128;

/// Key was rejected by service
/// Linux >= 2.6.12
pub const EKEYREJECTED: u16 = 129;

/// Owner died
/// Linux >= 2.6.12
pub const EOWNERDEAD: u16 = 130;

/// State not recoverable
/// Linux >= 2.6.12
pub const ENOTRECOVERABLE: u16 = 131;

/// Operation not possible due to RF-kill
/// Linux >= 2.6.31
pub const ERFKILL: u16 = 132;

/// Memory page has hardware error
/// Linux >= 2.6.39
pub const EHWPOISON: u16 = 133;

/// Wrong file type for the intended operation
/// Linux >= 7.2-rc1
pub const EFTYPE: u16 = 134;

/// Buffer or request is too small
///
/// This is an internal Linux error that's defined outside the Linux UAPI.
/// However, commit `18282100d7040614b553f1cad737cb689c04e2b9` deliberately
/// exposed it to userspace by preserving TCP device memory receive errors.
///
/// Linux >= 6.18
pub const ETOOSMALL: u16 = 525;

// Socket address structures.

/// One native base-pointer and size_t-length vector description.
///
/// The mutable pointer represents both input and output buffers.
/// The selected operation and descriptor interface determine
/// which accesses occur.
///
/// Linux 1.3.16 introduced an earlier layout with int length.
/// The kernel header changed that member to size_t in 2.1.11.
/// These native LP64 layouts are present on x86_64 from 2.5.5
/// and AArch64 from 3.7.
#[repr(C)]
pub struct iovec {
    /// Base address of the byte range.
    pub iov_base: *mut u8,

    /// Length of the byte range.
    pub iov_len: usize,
}

/// Size of [`sockaddr_un::sun_path`] in bytes.
/// TODO: pin down Linux version
pub const UNIX_PATH_MAX: usize = 108;

/// A Unix domain socket address:
/// family tag and 108 byte path.
#[repr(C)]
pub struct sockaddr_un {
    /// Always [`AF_UNIX`].
    pub sun_family: u16,

    /// The socket name.
    ///
    /// A file system address begins with a non-NUL byte
    /// and contains the file system path. Linux accepts
    /// the pathname with or without a terminating NUL byte
    /// and appends one internally when absent.
    ///
    /// A Linux abstract address *begins* with a NUL byte.
    /// Every subsequent byte included in the socket address
    /// length is part of the socket's abstract name.
    /// NUL bytes have no special meaning within it,
    /// the abstract name could be arbitrary binary data.
    ///
    /// Although this variable has `UNIX_PATH_MAX` bytes,
    /// Linux accepts smaller path buffers, and passing
    /// zero length `sun_path` to bind makes it autobind.
    /// Only bytes covered by the socket address length
    /// are significant, and those bytes could encompass
    /// just [`sockaddr_un::sun_family`].
    pub sun_path: [u8; UNIX_PATH_MAX],
}

// io_uring setup definitions

/// Offsets of submission-ring fields within the mapped ring region.
///
/// Access to the head, tail and flags in the submission ring
/// _must_ be synchronized. For details, refer to the
/// [synchronization requirements](crate::system_calls::io_uring_setup#synchronization).
///
/// Linux >= 5.1
#[repr(C)]
pub struct io_sqring_offsets {
    /// Offset of the kernel-consumed submission head.
    pub head: u32,

    /// Offset of the caller-published submission tail.
    pub tail: u32,

    /// Offset of the mask used to wrap submission indices.
    pub ring_mask: u32,

    /// Offset of the submission-ring entry count.
    pub ring_entries: u32,

    /// Offset of submission-ring state flags.
    pub flags: u32,

    /// Offset of the dropped-submission counter.
    pub dropped: u32,

    /// Submission-index-array offset, meaningful only on rings
    /// set up without IORING_SETUP_NO_SQARRAY.
    pub array: u32,

    /// Reserved. Linux ignores this field on input
    /// and sets it to zero on output.
    pub resv1: u32,

    /// Caller-provided SQE storage with NO_MMAP.
    /// Previously reserved.
    ///
    /// Linux >= 6.5
    pub user_addr: u64,
}

/// Offsets of completion-ring fields within the mapped ring region.
///
/// Access to the head, tail and flags in the completion ring
/// _must_ be synchronized. For details, refer to the
/// [synchronization requirements](crate::system_calls::io_uring_setup#synchronization).
///
/// Linux >= 5.1
#[repr(C)]
pub struct io_cqring_offsets {
    /// Offset of the caller-consumed completion head.
    pub head: u32,

    /// Offset of the kernel-published completion tail.
    pub tail: u32,

    /// Offset of the mask used to wrap completion indices.
    pub ring_mask: u32,

    /// Offset of the completion-ring entry count.
    pub ring_entries: u32,

    /// Offset of the completion-overflow counter.
    pub overflow: u32,

    /// Offset of the completion entries.
    pub cqes: u32,

    /// Completion-ring flags offset.
    /// If this offset is zero, the flags
    /// field is unavailable and must not
    /// be accessed.
    ///
    /// Previously reserved and always zero.
    ///
    /// Linux >= 5.8
    pub flags: u32,

    /// Reserved. Linux ignores this field on input
    /// and sets it to zero on output.
    pub resv1: u32,

    /// Caller-provided combined SQ/CQ ring storage with NO_MMAP.
    /// Previously reserved.
    ///
    /// Linux >= 6.5
    pub user_addr: u64,
}

/// Input and output parameters for the `io_uring_setup` system call.
/// Linux >= 5.1
#[repr(C)]
pub struct io_uring_params {
    /// Number of submission entries Linux created.
    pub sq_entries: u32,

    /// Number of completion entries Linux created.
    pub cq_entries: u32,

    /// Open set of `IORING_SETUP_*` flags.
    pub flags: u32,

    /// CPU used by the submission polling thread.
    pub sq_thread_cpu: u32,

    /// Milliseconds before an idle submission polling thread sleeps.
    pub sq_thread_idle: u32,

    /// Open set of returned `IORING_FEAT_*` flags.
    pub features: u32,

    /// Open io_uring file descriptor used with IORING_SETUP_ATTACH_WQ.
    pub wq_fd: u32,

    /// Reserved and required to be zero.
    pub resv: [u32; 3],

    /// Submission-ring field offsets.
    pub sq_off: io_sqring_offsets,

    /// Completion-ring field offsets.
    pub cq_off: io_cqring_offsets,
}

/// Use polled I/O completion.
/// Linux >= 5.1
pub const IORING_SETUP_IOPOLL: u32 = 1 << 0;
/// Use a kernel thread to poll for submissions.
/// Linux >= 5.1
pub const IORING_SETUP_SQPOLL: u32 = 1 << 1;
/// Pin a newly created submission polling thread to `sq_thread_cpu`.
/// Linux >= 5.1
pub const IORING_SETUP_SQ_AFF: u32 = 1 << 2;
/// Take the requested completion-ring size from `cq_entries`.
/// Linux >= 5.5
pub const IORING_SETUP_CQSIZE: u32 = 1 << 3;
/// Clamp excessive ring sizes instead of rejecting them.
/// Linux >= 5.6
pub const IORING_SETUP_CLAMP: u32 = 1 << 4;
/// Select another ring by `wq_fd`. With IORING_SETUP_SQPOLL,
/// request that the rings share a submission polling thread.
/// Linux >= 5.6
pub const IORING_SETUP_ATTACH_WQ: u32 = 1 << 5;
/// Create the ring disabled until registration enables it.
/// Linux >= 5.10
pub const IORING_SETUP_R_DISABLED: u32 = 1 << 6;
/// Continue submitting later entries after an error.
/// Linux >= 5.18
pub const IORING_SETUP_SUBMIT_ALL: u32 = 1 << 7;
/// Run completion task work cooperatively.
/// Linux >= 5.19
pub const IORING_SETUP_COOP_TASKRUN: u32 = 1 << 8;
/// Report pending task work through the submission-ring flags.
/// Linux >= 5.19
pub const IORING_SETUP_TASKRUN_FLAG: u32 = 1 << 9;
/// Use 128-byte submission queue entries.
/// Linux >= 5.19
pub const IORING_SETUP_SQE128: u32 = 1 << 10;
/// Use 32-byte completion queue entries.
/// Linux >= 5.19
pub const IORING_SETUP_CQE32: u32 = 1 << 11;
/// Promise that one task issues submissions.
/// Linux >= 6.0
pub const IORING_SETUP_SINGLE_ISSUER: u32 = 1 << 12;
/// Defer task work until the caller waits for completions.
/// Linux >= 6.1
pub const IORING_SETUP_DEFER_TASKRUN: u32 = 1 << 13;
/// Use caller-provided ring memory instead of kernel mappings.
/// Linux >= 6.5
pub const IORING_SETUP_NO_MMAP: u32 = 1 << 14;
/// Return only a registered-ring index rather than a file descriptor.
/// Linux >= 6.5
pub const IORING_SETUP_REGISTERED_FD_ONLY: u32 = 1 << 15;
/// Remove the submission index array indirection.
/// Linux >= 6.6
pub const IORING_SETUP_NO_SQARRAY: u32 = 1 << 16;
/// Delay completion polling briefly on an IOPOLL ring.
/// Linux >= 6.13
pub const IORING_SETUP_HYBRID_IOPOLL: u32 = 1 << 17;
/// Permit both 16-byte and 32-byte completion entries.
/// Linux >= 6.18
pub const IORING_SETUP_CQE_MIXED: u32 = 1 << 18;
/// Permit both 64-byte and 128-byte submission entries.
/// Linux >= 6.19
pub const IORING_SETUP_SQE_MIXED: u32 = 1 << 19;
/// Submit entries starting at the beginning of SQE memory.
/// Linux >= 7.0
pub const IORING_SETUP_SQ_REWIND: u32 = 1 << 20;

/// Submission and completion rings share one mapping.
/// Linux >= 5.4
pub const IORING_FEAT_SINGLE_MMAP: u32 = 1 << 0;
/// Retain excess completions internally when storage is available.
/// Allocation failure can still cause completion loss.
/// Linux >= 5.5
pub const IORING_FEAT_NODROP: u32 = 1 << 1;
/// Submission-only metadata can be reused after the SQE has been consumed.
/// Actual I/O buffers must remain valid for their operation-specific lifetime.
/// An SQPOLL enter return count alone does not establish consumption.
/// Linux >= 5.5
pub const IORING_FEAT_SUBMIT_STABLE: u32 = 1 << 2;
/// Read and write operations accept the current file position.
/// Linux >= 5.6
pub const IORING_FEAT_RW_CUR_POS: u32 = 1 << 3;
/// Requests use the current personality without explicit registration.
/// Linux >= 5.6
pub const IORING_FEAT_CUR_PERSONALITY: u32 = 1 << 4;
/// The ring supports the optimized poll implementation.
/// Linux >= 5.7
pub const IORING_FEAT_FAST_POLL: u32 = 1 << 5;
/// Poll requests accept the complete 32-bit event namespace.
/// Linux >= 5.9
pub const IORING_FEAT_POLL_32BITS: u32 = 1 << 6;
/// Submission polling accepts ordinary descriptors.
/// Linux >= 5.11
pub const IORING_FEAT_SQPOLL_NONFIXED: u32 = 1 << 7;
/// Extended `io_uring_enter` wait arguments are supported.
/// Linux >= 5.11
pub const IORING_FEAT_EXT_ARG: u32 = 1 << 8;
/// Use native asynchronous worker threads.
/// Linux >= 5.12
pub const IORING_FEAT_NATIVE_WORKERS: u32 = 1 << 9;
/// Registered resources support caller tags.
/// Linux >= 5.13
pub const IORING_FEAT_RSRC_TAGS: u32 = 1 << 10;
/// Support suppressing successful completions with IOSQE_CQE_SKIP_SUCCESS.
/// Linux >= 5.17
pub const IORING_FEAT_CQE_SKIP: u32 = 1 << 11;
/// Defer file assignment until a linked request starts,
/// allowing a descriptor installed by an earlier link
/// to be used.
/// Linux >= 5.18
pub const IORING_FEAT_LINKED_FILE: u32 = 1 << 12;
/// The target argument to io_uring_register can be a registered-ring index.
/// Linux >= 6.3
pub const IORING_FEAT_REG_REG_RING: u32 = 1 << 13;
/// Receive and send operations support buffer bundles.
/// Linux >= 6.10
pub const IORING_FEAT_RECVSEND_BUNDLE: u32 = 1 << 14;
/// Completion waits support minimum timeout values.
/// Linux >= 6.12
pub const IORING_FEAT_MIN_TIMEOUT: u32 = 1 << 15;
/// Read and write requests support attribute objects.
/// Linux >= 6.14
pub const IORING_FEAT_RW_ATTR: u32 = 1 << 16;
/// Requests can opt out of I/O-wait accounting.
/// Linux >= 6.15
pub const IORING_FEAT_NO_IOWAIT: u32 = 1 << 17;
/// With [`IORING_RSRC_UPDATE_EXTENDED`], [`IORING_REGISTER_BUFFERS_UPDATE`]
/// accepts an array of typed [`io_uring_regbuf_desc`] structures.
/// Linux >= 7.4
pub const IORING_FEAT_REGBUF_TYPES: u32 = 1 << 18;

/// Mapping offset for the submission ring.
/// Linux >= 5.1
pub const IORING_OFF_SQ_RING: u64 = 0x0000_0000;
/// Mapping offset for the completion ring.
/// Linux >= 5.1
pub const IORING_OFF_CQ_RING: u64 = 0x0800_0000;
/// Mapping offset for submission queue entries.
/// Linux >= 5.1
pub const IORING_OFF_SQES: u64 = 0x1000_0000;
/// Base mapping offset for a kernel-allocated provided-buffer ring.
/// Linux >= 6.4
pub const IORING_OFF_PBUF_RING: u64 = 0x8000_0000;
/// Shift applied to a provided-buffer group identifier in a mapping offset.
/// Linux >= 6.4
pub const IORING_OFF_PBUF_SHIFT: u32 = 16;
/// Mask selecting an io_uring mapping region.
/// Linux >= 6.4
pub const IORING_OFF_MMAP_MASK: u64 = 0xf800_0000;

// io_uring submission, completion, and entry definitions.

/// One 64-byte io_uring submission queue entry.
///
/// Several fields are physical union slots:
///
///  - `off` also carries `addr2` or a command operation
///  - `addr` also carries `splice_off_in`
///  - `rw_flags` carries operation-specific flags
///  - `buf_index` also carries a buffer group
///  - `splice_fd_in` has several descriptor/index aliases
///  - the final sixteen bytes carry attributes,
///    socket option values, or command data
///
/// Rings created with [`IORING_SETUP_SQE128`] give each entry
/// another 64 bytes. Those bytes are not part of this fixed
/// header and must be included in the caller's stride. With
/// [`IORING_SETUP_SQE_MIXED`], a 128-byte operation instead
/// occupies two consecutive 64-byte slots.
///
/// Linux >= 5.1
#[repr(C)]
pub struct io_uring_sqe {
    /// The operation to perform. For example, [`IORING_OP_NOP`].
    pub opcode: u8,

    /// A bitmask of `IOSQE_*` submission flags.
    pub flags: u8,

    /// I/O priority or operation-specific 16-bit flags.
    pub ioprio: u16,

    /// Operation file descriptor or registered-file index.
    pub fd: i32,

    /// File offset, second encoded address, or command operation slot.
    pub off: u64,

    /// Encoded buffer address, input splice offset, or socket option slot.
    pub addr: u64,

    /// Buffer length, vector count, or operation-specific scalar.
    pub len: u32,

    /// Read/write flags or another operation-specific flag namespace.
    pub rw_flags: u32,

    /// Initial caller-supplied request identifier. Operations such as poll
    /// updates can replace the identifier used in later completions.
    pub user_data: u64,

    /// Registered buffer index or selected buffer group.
    pub buf_index: u16,

    /// Registered personality identifier.
    pub personality: u16,

    /// Input splice descriptor or operation-specific descriptor/index slot.
    pub splice_fd_in: i32,

    /// Third encoded address, attribute pointer, or socket option value.
    pub addr3: u64,

    /// Reserved or operation-specific second 64-bit tail slot.
    pub __pad2: u64,
}

/// One ordinary 16-byte io_uring completion queue entry.
///
/// Rings created with [`IORING_SETUP_CQE32`] give each entry
/// another sixteen bytes. Those bytes are not part of this
/// fixed header and must be included in the caller's stride.
/// With [`IORING_SETUP_CQE_MIXED`], [`IORING_CQE_F_32`] marks
/// a completion using two 16-byte slots. A padding entry marked
/// with [`IORING_CQE_F_SKIP`] uses one slot and carries no
/// operation result.
///
/// Linux >= 5.1
#[repr(C)]
pub struct io_uring_cqe {
    /// The request's current identifier, normally the value of
    /// [`io_uring_sqe::user_data`]. A poll update can replace it.
    /// Auxiliary completions can carry a message or a resource tag
    /// and need not identify a local request.
    pub user_data: u64,

    /// For a request completion, the result or negated error number.
    /// Auxiliary completions can instead carry source-specific data,
    /// such as a message value.
    pub res: i32,

    /// A bitmask of `IORING_CQE_F_*` flags and any associated data.
    pub flags: u32,
}

/// Extended [wait arguments](crate::system_calls::io_uring_enter#wait-arguments)
/// for [`IORING_ENTER_EXT_ARG`].
///
/// Pointer fields are userspace addresses encoded as 64-bit integers.
///
/// Linux >= 5.11
#[repr(C)]
pub struct io_uring_getevents_arg {
    /// Address of a temporary kernel signal mask, or zero to leave it unchanged.
    pub sigmask: u64,

    /// Size of the signal set in bytes. Ignored if `sigmask` is zero.
    pub sigmask_sz: u32,

    /// Initial wait interval in microseconds, or zero to disable it.
    ///
    /// Linux >= 6.12
    pub min_wait_usec: u32,

    /// Address of the timeout as a [`__kernel_timespec`], or zero to omit it.
    pub ts: u64,
}

/// Registered [wait arguments](crate::system_calls::io_uring_enter#wait-arguments)
/// for [`IORING_ENTER_EXT_ARG_REG`].
///
/// The offset passed to [`io_uring_enter`](crate::system_calls::io_uring_enter)
/// locates this structure within the registered memory region.
///
/// Linux >= 6.13
#[repr(C)]
pub struct io_uring_reg_wait {
    /// Relative or absolute timeout. Ignored unless [`IORING_REG_WAIT_TS`] is set.
    pub ts: __kernel_timespec,

    /// Initial wait interval in microseconds, or zero to disable it.
    pub min_wait_usec: u32,

    /// A bitmask of `IORING_REG_WAIT_*` flags.
    pub flags: u32,

    /// Address of a temporary kernel signal mask, or zero to leave it unchanged.
    pub sigmask: u64,

    /// Size of the signal set in bytes. Ignored if `sigmask` is zero.
    pub sigmask_sz: u32,

    /// Reserved. Initialize to zero. Linux currently ignores this field.
    pub pad: [u32; 3],

    /// Reserved. Initialize to zero. Linux currently ignores this field.
    pub pad2: [u64; 2],
}

/// Wait for completions after submitting available entries.
/// Linux >= 5.1
pub const IORING_ENTER_GETEVENTS: u32 = 1 << 0;
/// Wake a sleeping submission polling thread.
/// Linux >= 5.1
pub const IORING_ENTER_SQ_WAKEUP: u32 = 1 << 1;
/// Wait for the submission polling thread to make room in the submission queue.
/// Linux >= 5.10
pub const IORING_ENTER_SQ_WAIT: u32 = 1 << 2;
/// Interpret the wait argument as [`io_uring_getevents_arg`].
/// Linux >= 5.11
pub const IORING_ENTER_EXT_ARG: u32 = 1 << 3;
/// Interpret the ring selector as a registered-ring index.
/// Linux >= 5.18
pub const IORING_ENTER_REGISTERED_RING: u32 = 1 << 4;
/// Interpret an extended timeout as an absolute clock value.
/// Linux >= 6.12
pub const IORING_ENTER_ABS_TIMER: u32 = 1 << 5;
/// With [`IORING_ENTER_EXT_ARG`], interpret the wait argument as a
/// byte offset to an [`io_uring_reg_wait`] in registered memory.
/// Linux >= 6.13
pub const IORING_ENTER_EXT_ARG_REG: u32 = 1 << 6;
/// Do not account this wait as I/O wait.
/// Linux >= 6.15
pub const IORING_ENTER_NO_IOWAIT: u32 = 1 << 7;

/// The submission polling thread needs an explicit wakeup.
/// Linux >= 5.1
pub const IORING_SQ_NEED_WAKEUP: u32 = 1 << 0;
/// Completions overflowed the mapped completion ring.
/// Linux >= 5.8
pub const IORING_SQ_CQ_OVERFLOW: u32 = 1 << 1;
/// Completion task work needs a kernel entry.
/// Linux >= 5.19
pub const IORING_SQ_TASKRUN: u32 = 1 << 2;
/// Disable event-file-descriptor completion notifications.
/// Linux >= 5.8
pub const IORING_CQ_EVENTFD_DISABLED: u32 = 1 << 0;

/// Use a registered descriptor from the fixed file table.
/// Linux >= 5.1
pub const IOSQE_FIXED_FILE: u8 = 1 << 0;
/// Issue after every previously submitted request completes.
/// Linux >= 5.2
pub const IOSQE_IO_DRAIN: u8 = 1 << 1;
/// Link the next submission to this request's success.
/// Linux >= 5.3
pub const IOSQE_IO_LINK: u8 = 1 << 2;
/// Link the next submission even if this request fails.
/// Linux >= 5.5
pub const IOSQE_IO_HARDLINK: u8 = 1 << 3;
/// Force asynchronous issue.
/// Linux >= 5.6
pub const IOSQE_ASYNC: u8 = 1 << 4;
/// Select a buffer from the named buffer group.
/// Linux >= 5.7
pub const IOSQE_BUFFER_SELECT: u8 = 1 << 5;
/// Omit the completion entry when the request succeeds.
/// Linux >= 5.17
pub const IOSQE_CQE_SKIP_SUCCESS: u8 = 1 << 6;

/// Completion selected a provided buffer.
/// Linux >= 5.7
pub const IORING_CQE_F_BUFFER: u32 = 1 << 0;
/// The request will produce further completions.
/// Linux >= 5.13
pub const IORING_CQE_F_MORE: u32 = 1 << 1;
/// A receive completed while the socket still had unread data.
/// Linux >= 5.19
pub const IORING_CQE_F_SOCK_NONEMPTY: u32 = 1 << 2;
/// Completion is a zero-copy notification.
/// Linux >= 6.0
pub const IORING_CQE_F_NOTIF: u32 = 1 << 3;
/// The selected provided buffer will receive further completions.
/// Linux >= 6.12
pub const IORING_CQE_F_BUF_MORE: u32 = 1 << 4;
/// Ignore this completion slot because it only pads a mixed-size wrap.
/// Linux >= 6.18
pub const IORING_CQE_F_SKIP: u32 = 1 << 5;
/// This completion consumes two ordinary completion slots.
/// Linux >= 6.18
pub const IORING_CQE_F_32: u32 = 1 << 15;
/// Shift of the buffer identifier when [`IORING_CQE_F_BUFFER`] is set.
/// Linux >= 5.7
pub const IORING_CQE_BUFFER_SHIFT: u32 = 16;

/// Bit position of [`IORING_CQE_F_TSTAMP_HW`] in a transmit timestamp completion.
/// Linux >= 6.17
pub const IORING_TIMESTAMP_HW_SHIFT: u32 = 16;
/// Shift of the timestamp type in a transmit timestamp completion.
/// Linux >= 6.17
pub const IORING_TIMESTAMP_TYPE_SHIFT: u32 = IORING_TIMESTAMP_HW_SHIFT + 1;
/// The transmit timestamp reported by `SOCKET_URING_OP_TX_TIMESTAMP`
/// was generated by the hardware.
/// Linux >= 6.17
pub const IORING_CQE_F_TSTAMP_HW: u32 = 1 << IORING_TIMESTAMP_HW_SHIFT;

/// Registered wait object uses its timeout field.
/// Linux >= 6.13
pub const IORING_REG_WAIT_TS: u32 = 1 << 0;

/// No operation.
/// Linux >= 5.1
pub const IORING_OP_NOP: u8 = 0;
/// Vectored read.
/// Linux >= 5.1
pub const IORING_OP_READV: u8 = 1;
/// Vectored write.
/// Linux >= 5.1
pub const IORING_OP_WRITEV: u8 = 2;
/// Synchronize file contents.
/// Linux >= 5.1
pub const IORING_OP_FSYNC: u8 = 3;
/// Read into a registered buffer.
/// Linux >= 5.1
pub const IORING_OP_READ_FIXED: u8 = 4;
/// Write from a registered buffer.
/// Linux >= 5.1
pub const IORING_OP_WRITE_FIXED: u8 = 5;
/// Add a poll request.
/// Linux >= 5.1
pub const IORING_OP_POLL_ADD: u8 = 6;
/// Remove or update a poll request.
/// Linux >= 5.1
pub const IORING_OP_POLL_REMOVE: u8 = 7;
/// Synchronize a file range.
/// Linux >= 5.2
pub const IORING_OP_SYNC_FILE_RANGE: u8 = 8;
/// Send a message through a socket.
/// Linux >= 5.3
pub const IORING_OP_SENDMSG: u8 = 9;
/// Receive a message from a socket.
/// Linux >= 5.3
pub const IORING_OP_RECVMSG: u8 = 10;
/// Complete after a timeout.
/// Linux >= 5.4
pub const IORING_OP_TIMEOUT: u8 = 11;
/// Remove or update a timeout.
/// Linux >= 5.5
pub const IORING_OP_TIMEOUT_REMOVE: u8 = 12;
/// Accept a socket connection.
/// Linux >= 5.5
pub const IORING_OP_ACCEPT: u8 = 13;
/// Cancel an asynchronous request.
/// Linux >= 5.5
pub const IORING_OP_ASYNC_CANCEL: u8 = 14;
/// Bound a linked request by a timeout.
/// Linux >= 5.5
pub const IORING_OP_LINK_TIMEOUT: u8 = 15;
/// Connect a socket.
/// Linux >= 5.5
pub const IORING_OP_CONNECT: u8 = 16;
/// Allocate or deallocate a file range.
/// Linux >= 5.6
pub const IORING_OP_FALLOCATE: u8 = 17;
/// Open a path relative to a directory descriptor.
/// Linux >= 5.6
pub const IORING_OP_OPENAT: u8 = 18;
/// Close a file descriptor.
/// Linux >= 5.6
pub const IORING_OP_CLOSE: u8 = 19;
/// Update the registered-file table.
/// Linux >= 5.6
pub const IORING_OP_FILES_UPDATE: u8 = 20;
/// Read extended file status.
/// Linux >= 5.6
pub const IORING_OP_STATX: u8 = 21;
/// Read from a file or socket.
/// Linux >= 5.6
pub const IORING_OP_READ: u8 = 22;
/// Write to a file or socket.
/// Linux >= 5.6
pub const IORING_OP_WRITE: u8 = 23;
/// Advise Linux about file access.
/// Linux >= 5.6
pub const IORING_OP_FADVISE: u8 = 24;
/// Advise Linux about memory access.
/// Linux >= 5.6
pub const IORING_OP_MADVISE: u8 = 25;
/// Send bytes through a socket.
/// Linux >= 5.6
pub const IORING_OP_SEND: u8 = 26;
/// Receive bytes from a socket.
/// Linux >= 5.6
pub const IORING_OP_RECV: u8 = 27;
/// Open a path with an extensible argument object.
/// Linux >= 5.6
pub const IORING_OP_OPENAT2: u8 = 28;
/// Modify an epoll interest list.
/// Linux >= 5.6
pub const IORING_OP_EPOLL_CTL: u8 = 29;
/// Splice bytes between descriptors.
/// Linux >= 5.7
pub const IORING_OP_SPLICE: u8 = 30;
/// Register provided buffers for selection.
/// Linux >= 5.7
pub const IORING_OP_PROVIDE_BUFFERS: u8 = 31;
/// Remove provided buffers.
/// Linux >= 5.7
pub const IORING_OP_REMOVE_BUFFERS: u8 = 32;
/// Tee pipe contents.
/// Linux >= 5.8
pub const IORING_OP_TEE: u8 = 33;
/// Shut down a socket.
/// Linux >= 5.11
pub const IORING_OP_SHUTDOWN: u8 = 34;
/// Rename a path relative to directory descriptors.
/// Linux >= 5.11
pub const IORING_OP_RENAMEAT: u8 = 35;
/// Unlink a path relative to a directory descriptor.
/// Linux >= 5.11
pub const IORING_OP_UNLINKAT: u8 = 36;
/// Create a directory relative to a directory descriptor.
/// Linux >= 5.15
pub const IORING_OP_MKDIRAT: u8 = 37;
/// Create a symbolic link relative to a directory descriptor.
/// Linux >= 5.15
pub const IORING_OP_SYMLINKAT: u8 = 38;
/// Create a hard link relative to directory descriptors.
/// Linux >= 5.15
pub const IORING_OP_LINKAT: u8 = 39;
/// Send a message to an io_uring instance.
/// Linux >= 5.18
pub const IORING_OP_MSG_RING: u8 = 40;
/// Set an extended attribute through a descriptor.
/// Linux >= 5.19
pub const IORING_OP_FSETXATTR: u8 = 41;
/// Set an extended attribute through a path.
/// Linux >= 5.19
pub const IORING_OP_SETXATTR: u8 = 42;
/// Read an extended attribute through a descriptor.
/// Linux >= 5.19
pub const IORING_OP_FGETXATTR: u8 = 43;
/// Read an extended attribute through a path.
/// Linux >= 5.19
pub const IORING_OP_GETXATTR: u8 = 44;
/// Create a socket.
/// Linux >= 5.19
pub const IORING_OP_SOCKET: u8 = 45;
/// Issue a device-specific io_uring command.
/// Linux >= 5.19
pub const IORING_OP_URING_CMD: u8 = 46;
/// Send bytes with zero-copy notification.
/// Linux >= 6.0
pub const IORING_OP_SEND_ZC: u8 = 47;
/// Send a message with zero-copy notification.
/// Linux >= 6.1
pub const IORING_OP_SENDMSG_ZC: u8 = 48;
/// Issue a multishot read.
/// Linux >= 6.7
pub const IORING_OP_READ_MULTISHOT: u8 = 49;
/// Wait for process state changes.
/// Linux >= 6.7
pub const IORING_OP_WAITID: u8 = 50;
/// Wait on a futex.
/// Linux >= 6.7
pub const IORING_OP_FUTEX_WAIT: u8 = 51;
/// Wake futex waiters.
/// Linux >= 6.7
pub const IORING_OP_FUTEX_WAKE: u8 = 52;
/// Wait on a vector of futexes.
/// Linux >= 6.7
pub const IORING_OP_FUTEX_WAITV: u8 = 53;
/// Install a registered direct descriptor into the descriptor table.
/// Linux >= 6.8
pub const IORING_OP_FIXED_FD_INSTALL: u8 = 54;
/// Truncate a file.
/// Linux >= 6.9
pub const IORING_OP_FTRUNCATE: u8 = 55;
/// Bind a socket address.
/// Linux >= 6.11
pub const IORING_OP_BIND: u8 = 56;
/// Begin listening on a socket.
/// Linux >= 6.11
pub const IORING_OP_LISTEN: u8 = 57;
/// Receive bytes through the zero-copy receive interface.
/// Linux >= 6.15
pub const IORING_OP_RECV_ZC: u8 = 58;
/// Wait for epoll events.
/// Linux >= 6.15
pub const IORING_OP_EPOLL_WAIT: u8 = 59;
/// Vectored read into ranges of one registered data buffer.
/// The iovec array itself is ordinary submission input.
/// Linux >= 6.15
pub const IORING_OP_READV_FIXED: u8 = 60;
/// Vectored write from ranges of one registered data buffer.
/// The iovec array itself is ordinary submission input.
/// Linux >= 6.15
pub const IORING_OP_WRITEV_FIXED: u8 = 61;
/// Create a pipe.
/// Linux >= 6.16
pub const IORING_OP_PIPE: u8 = 62;
/// 128-byte no-operation request.
/// Linux >= 6.19
pub const IORING_OP_NOP128: u8 = 63;
/// 128-byte device-specific command.
/// Linux >= 6.19
pub const IORING_OP_URING_CMD128: u8 = 64;
/// Exclusive upper bound for the operation codes in this header snapshot.
/// This value (65) dates to Linux 6.19; the symbol existed earlier with
/// smaller values. Probe the running kernel for supported operations.
pub const IORING_OP_LAST: u8 = 65;

// io_uring registration operations

/// Register fixed buffers.
/// Linux >= 5.1
pub const IORING_REGISTER_BUFFERS: u32 = 0;
/// Remove fixed-buffer registration.
/// Linux >= 5.1
pub const IORING_UNREGISTER_BUFFERS: u32 = 1;
/// Register fixed files.
/// Linux >= 5.1
pub const IORING_REGISTER_FILES: u32 = 2;
/// Remove fixed-file registration.
/// Linux >= 5.1
pub const IORING_UNREGISTER_FILES: u32 = 3;
/// Register an event file descriptor for completion notifications.
/// Linux >= 5.2
pub const IORING_REGISTER_EVENTFD: u32 = 4;
/// Remove completion event-file-descriptor registration.
/// Linux >= 5.2
pub const IORING_UNREGISTER_EVENTFD: u32 = 5;
/// Update registered fixed-file slots.
/// Linux >= 5.5
pub const IORING_REGISTER_FILES_UPDATE: u32 = 6;
/// Register asynchronous event-file-descriptor notifications.
/// Linux >= 5.6
pub const IORING_REGISTER_EVENTFD_ASYNC: u32 = 7;
/// Query the submission operations implemented by the running kernel.
/// Linux >= 5.6
pub const IORING_REGISTER_PROBE: u32 = 8;
/// Register the caller's credentials as a personality.
/// Linux >= 5.6
pub const IORING_REGISTER_PERSONALITY: u32 = 9;
/// Remove a registered personality.
/// Linux >= 5.6
pub const IORING_UNREGISTER_PERSONALITY: u32 = 10;
/// Restrict operations on a disabled ring or for the calling task.
/// Linux >= 5.10
pub const IORING_REGISTER_RESTRICTIONS: u32 = 11;
/// Enable a ring created disabled.
/// Linux >= 5.10
pub const IORING_REGISTER_ENABLE_RINGS: u32 = 12;
/// Register fixed files with tags or sparse slots.
/// Linux >= 5.13
pub const IORING_REGISTER_FILES2: u32 = 13;
/// Update registered fixed files and their tags.
/// Linux >= 5.13
pub const IORING_REGISTER_FILES_UPDATE2: u32 = 14;
/// Register fixed buffers with tags or sparse slots.
/// Linux >= 5.13
pub const IORING_REGISTER_BUFFERS2: u32 = 15;
/// Update registered fixed buffers and their tags.
/// Linux >= 5.13
pub const IORING_REGISTER_BUFFERS_UPDATE: u32 = 16;
/// Set io-wq worker CPU affinity.
/// Linux >= 5.14
pub const IORING_REGISTER_IOWQ_AFF: u32 = 17;
/// Clear io-wq worker CPU affinity.
/// Linux >= 5.14
pub const IORING_UNREGISTER_IOWQ_AFF: u32 = 18;
/// Set or query io-wq worker limits.
/// Linux >= 5.15
pub const IORING_REGISTER_IOWQ_MAX_WORKERS: u32 = 19;
/// Install ring handles in the calling task's private registered-ring table.
/// Linux >= 5.18
pub const IORING_REGISTER_RING_FDS: u32 = 20;
/// Remove registered io_uring descriptors.
/// Linux >= 5.18
pub const IORING_UNREGISTER_RING_FDS: u32 = 21;
/// Register a provided-buffer ring.
/// Linux >= 5.19
pub const IORING_REGISTER_PBUF_RING: u32 = 22;
/// Remove a provided-buffer ring.
/// Linux >= 5.19
pub const IORING_UNREGISTER_PBUF_RING: u32 = 23;
/// Cancel matching requests synchronously.
/// Linux >= 6.0
pub const IORING_REGISTER_SYNC_CANCEL: u32 = 24;
/// Reserve a fixed-file allocation range.
/// Linux >= 6.0
pub const IORING_REGISTER_FILE_ALLOC_RANGE: u32 = 25;
/// Read the state of a provided-buffer group.
/// Linux >= 6.8
pub const IORING_REGISTER_PBUF_STATUS: u32 = 26;
/// Configure network busy polling.
/// Linux >= 6.9
pub const IORING_REGISTER_NAPI: u32 = 27;
/// Remove network busy-poll configuration.
/// Linux >= 6.9
pub const IORING_UNREGISTER_NAPI: u32 = 28;
/// Select the clock used by the ring.
/// Linux >= 6.12
pub const IORING_REGISTER_CLOCK: u32 = 29;
/// Clone registered buffers from another ring.
/// Linux >= 6.12
pub const IORING_REGISTER_CLONE_BUFFERS: u32 = 30;
/// Send a message-ring request without a local ring descriptor.
/// Linux >= 6.13
pub const IORING_REGISTER_SEND_MSG_RING: u32 = 31;
/// Register or import a zero-copy receive queue.
/// Linux >= 6.15
pub const IORING_REGISTER_ZCRX_IFQ: u32 = 32;
/// Resize the submission and completion rings.
/// Linux >= 6.13
pub const IORING_REGISTER_RESIZE_RINGS: u32 = 33;
/// Register one parameter region backed by caller or kernel memory.
/// Linux >= 6.13
pub const IORING_REGISTER_MEM_REGION: u32 = 34;
/// Query io_uring capabilities.
/// Linux >= 6.18
pub const IORING_REGISTER_QUERY: u32 = 35;
/// Configure the zero-copy receive interface.
/// Linux >= 6.19
pub const IORING_REGISTER_ZCRX_CTRL: u32 = 36;
/// Register an io_uring BPF filter.
/// Linux >= 7.0
pub const IORING_REGISTER_BPF_FILTER: u32 = 37;
/// Exclusive upper bound for registration codes in this header snapshot.
/// The symbol existed earlier with smaller values. Use [`IORING_REGISTER_QUERY`]
/// to find out how many operations the running kernel knows.
/// Linux >= 7.0 for this value.
pub const IORING_REGISTER_LAST: u32 = 38;

/// Interpret the ring selector as a registered-ring index.
/// Linux >= 6.3
pub const IORING_REGISTER_USE_REGISTERED_RING: u32 = 1 << 31;

/// Index of the limit for bounded workers in [`IORING_REGISTER_IOWQ_MAX_WORKERS`].
/// Linux >= 5.15
pub const IO_WQ_BOUND: usize = 0;
/// Index of the limit for unbounded workers in [`IORING_REGISTER_IOWQ_MAX_WORKERS`].
/// Linux >= 5.15
pub const IO_WQ_UNBOUND: usize = 1;

/// Create a sparse registered-resource table.
/// Linux >= 5.19
pub const IORING_RSRC_REGISTER_SPARSE: u32 = 1 << 0;
/// Update buffers using an array of [`io_uring_regbuf_desc`] entries.
/// Linux >= 7.4
pub const IORING_RSRC_UPDATE_EXTENDED: u32 = 1 << 1;
/// Clear the registered buffer slot.
/// Linux >= 7.4
pub const IO_REGBUF_TYPE_EMPTY: u32 = 0;
/// Register a range of user memory.
/// Linux >= 7.4
pub const IO_REGBUF_TYPE_UADDR: u32 = 1;
/// Register a DMA buffer for use with a target file.
/// Linux >= 7.4
pub const IO_REGBUF_TYPE_DMABUF: u32 = 2;
/// Exclusive upper bound for registered buffer types.
/// Linux >= 7.4
pub const __IO_REGBUF_TYPE_MAX: u32 = 3;

/// Interpret [`io_uring_clone_buffers::src_fd`] as a registered-ring index.
/// Linux >= 6.12
pub const IORING_REGISTER_SRC_REGISTERED: u32 = 1 << 0;
/// Replace destination buffers while cloning registrations.
/// Linux >= 6.13
pub const IORING_REGISTER_DST_REPLACE: u32 = 1 << 1;
/// Ask Linux to allocate memory for a provided-buffer ring.
/// Linux >= 6.4
pub const IOU_PBUF_RING_MMAP: u16 = 1;
/// Permit incremental consumption from a provided-buffer ring.
/// Linux >= 6.12
pub const IOU_PBUF_RING_INC: u16 = 2;
/// Linux implements the probed operation. A ring can still disallow it.
/// Linux >= 5.6
pub const IO_URING_OP_SUPPORTED: u16 = 1 << 0;
/// Leave one registered-file slot unchanged during an update.
/// Linux >= 5.12
pub const IORING_REGISTER_FILES_SKIP: i32 = -2;
/// Ask Linux to allocate a free direct-file slot.
/// Linux >= 5.19
pub const IORING_FILE_INDEX_ALLOC: u32 = u32::MAX;

/// Send a completion with the data in the SQE's `off` and `len` fields.
/// Linux >= 6.0
pub const IORING_MSG_DATA: u64 = 0;
/// Transfer a registered file between rings via a submitted SQE.
/// Linux >= 6.0
pub const IORING_MSG_SEND_FD: u64 = 1;
/// Suppress the target completion for [`IORING_MSG_SEND_FD`].
/// Linux >= 6.0
pub const IORING_MSG_RING_CQE_SKIP: u32 = 1 << 0;
/// Pass the bits of [`io_uring_sqe::splice_fd_in`] as completion flags.
/// Linux >= 6.3
pub const IORING_MSG_RING_FLAGS_PASS: u32 = 1 << 1;

/// Restriction permits one `io_uring_register` operation.
/// Linux >= 5.10
pub const IORING_RESTRICTION_REGISTER_OP: u16 = 0;
/// Restriction permits one submission operation.
/// Linux >= 5.10
pub const IORING_RESTRICTION_SQE_OP: u16 = 1;
/// Restriction permits selected submission flags.
/// Linux >= 5.10
pub const IORING_RESTRICTION_SQE_FLAGS_ALLOWED: u16 = 2;
/// Restriction requires selected submission flags.
/// Linux >= 5.10
pub const IORING_RESTRICTION_SQE_FLAGS_REQUIRED: u16 = 3;
/// One past the highest restriction operation.
/// Linux >= 5.10
pub const IORING_RESTRICTION_LAST: u16 = 4;

/// Region memory is supplied by the caller.
/// Linux >= 6.13
pub const IORING_MEM_REGION_TYPE_USER: u32 = 1;
/// Expose a registered region as fixed wait arguments.
/// Linux >= 6.13
pub const IORING_MEM_REGION_REG_WAIT_ARG: u64 = 1;

/// Deprecated fixed-file update argument.
/// `fds` encodes a pointer to an array of
/// signed file descriptors.
/// Linux >= 5.5
#[repr(C, align(8))]
pub struct io_uring_files_update {
    /// First fixed-file slot to update.
    pub offset: u32,

    /// Reserved and required to be zero.
    pub resv: u32,

    /// Encoded pointer to the descriptor array.
    pub fds: u64,
}

/// Description of a memory region for parameters or a receive refill queue.
/// [`IORING_MEM_REGION_TYPE_USER`] selects caller memory.
/// Otherwise Linux allocates the pages and returns a mapping offset.
/// Linux >= 6.13
#[repr(C)]
pub struct io_uring_region_desc {
    /// Start of the region in caller memory.
    pub user_addr: u64,

    /// Length of the region in bytes.
    pub size: u64,

    /// Open region flag namespace.
    pub flags: u32,

    /// Reserved identifier. Set it to zero on input.
    pub id: u32,

    /// Zero on input. Linux returns the mapping offset for kernel memory here.
    pub mmap_offset: u64,

    /// Reserved and required to be zero.
    pub __resv: [u64; 4],
}

/// Register one io_uring parameter region with [`IORING_REGISTER_MEM_REGION`].
/// A second registration on the same ring fails with [`-EBUSY`](crate::Errno::EBUSY).
/// Linux >= 6.13
#[repr(C)]
pub struct io_uring_mem_region_reg {
    /// Encoded address of one readable and writable [`io_uring_region_desc`].
    pub region_uptr: u64,

    /// Zero or [`IORING_MEM_REGION_REG_WAIT_ARG`].
    pub flags: u64,

    /// Reserved and required to be zero.
    pub __resv: [u64; 2],
}

/// Register fixed files or buffers, optionally with resource tags.
/// Linux >= 5.13
#[repr(C, align(8))]
pub struct io_uring_rsrc_register {
    /// Number of resources.
    pub nr: u32,

    /// Zero or [`IORING_RSRC_REGISTER_SPARSE`].
    /// Reserved and zero in earlier kernels.
    ///
    /// Linux >= 5.19
    pub flags: u32,

    /// Reserved and required to be zero.
    pub resv2: u64,

    /// Encoded address of `nr` signed descriptors
    /// or [`iovec`] entries. Set to zero for a
    /// sparse table.
    pub data: u64,

    /// Encoded pointer to optional 64-bit tags.
    pub tags: u64,
}

/// Update registered resources.
/// Linux >= 5.12
#[repr(C, align(8))]
pub struct io_uring_rsrc_update {
    /// First slot to update. For ring registration,
    /// supply a specific slot or `u32::MAX` and Linux
    /// writes back the assigned slot. Ring unregistration
    /// uses the slot to remove.
    pub offset: u32,

    /// Reserved and required to be zero.
    pub resv: u32,

    /// Encoded pointer to replacement resources for resource updates.
    /// Ring registration takes an ordinary ring descriptor value here.
    /// Ring unregistration requires zero.
    pub data: u64,
}

/// Update registered resources and their tags.
/// Linux >= 5.13
#[repr(C, align(8))]
pub struct io_uring_rsrc_update2 {
    /// First resource slot to update.
    pub offset: u32,

    /// Buffer updates accept [`IORING_RSRC_UPDATE_EXTENDED`].
    /// File updates require zero.
    /// Reserved and zero in earlier kernels.
    /// Linux >= 7.4
    pub flags: u32,

    /// Encoded address of `nr` signed descriptors for file updates.
    /// For buffer updates, supply [`iovec`] entries or, with
    /// [`IORING_RSRC_UPDATE_EXTENDED`], [`io_uring_regbuf_desc`] entries.
    pub data: u64,

    /// Encoded address of `nr` 64-bit tags, or zero to omit tags.
    pub tags: u64,

    /// Number of resource slots to update.
    pub nr: u32,

    /// Reserved and required to be zero.
    pub resv2: u32,
}

/// One buffer slot for [`IORING_REGISTER_BUFFERS_UPDATE`]
/// with [`IORING_RSRC_UPDATE_EXTENDED`]. Zero the fields
/// unused by the selected type.
/// Linux >= 7.4
#[repr(C)]
pub struct io_uring_regbuf_desc {
    /// [`IO_REGBUF_TYPE_EMPTY`], [`IO_REGBUF_TYPE_UADDR`] or [`IO_REGBUF_TYPE_DMABUF`].
    pub r#type: u32,

    /// Linux currently requires zero.
    pub flags: u32,

    /// Length of the user memory range in bytes.
    pub size: u64,

    /// Starting address of the user memory range.
    pub uaddr: u64,

    /// DMA buffer file descriptor.
    pub dmabuf_fd: i32,

    /// Descriptor of the file that will use the DMA buffer.
    pub target_fd: i32,

    /// Reserved and required to be zero.
    pub __resv: [u64; 6],
}

/// Support information for one io_uring submission operation.
/// Linux >= 5.6
#[repr(C)]
pub struct io_uring_probe_op {
    /// Submission operation number.
    pub op: u8,

    /// Reserved and required to be zero.
    pub resv: u8,

    /// Open `IO_URING_OP_*` support flags.
    pub flags: u16,

    /// Reserved and required to be zero.
    pub resv2: u32,
}

/// Fixed header of an io_uring operation probe.
///
/// The variable-length [`io_uring_probe_op`] array
/// immediately follows this header in the caller-provided
/// allocation. Zero both the header and the entries before
/// [`IORING_REGISTER_PROBE`].
///
/// Linux >= 5.6
#[repr(C)]
pub struct io_uring_probe {
    /// Highest operation number Linux knows.
    pub last_op: u8,

    /// Number of operation records Linux returned.
    pub ops_len: u8,

    /// Reserved and required to be zero.
    pub resv: u16,

    /// Reserved and required to be zero.
    pub resv2: [u32; 3],
}

/// One ring or task restriction for [`IORING_REGISTER_RESTRICTIONS`].
/// Linux >= 5.10
#[repr(C)]
pub struct io_uring_restriction {
    /// Open `IORING_RESTRICTION_*` operation.
    pub opcode: u16,

    /// Register operation, SQE operation, or SQE flags selected by `opcode`.
    pub argument: u8,

    /// Reserved. Initialize to zero. Linux currently ignores this field.
    pub resv: u8,

    /// Reserved. Initialize to zero. Linux currently ignores this field.
    pub resv2: [u32; 3],
}

/// Header for [`IORING_REGISTER_RESTRICTIONS`] with `ring` set to `u32::MAX`.
/// The [`io_uring_restriction`] array immediately follows this header.
/// Linux >= 7.0
#[repr(C)]
pub struct io_uring_task_restriction {
    /// Linux currently requires zero.
    pub flags: u16,

    /// Number of entries in the trailing array.
    pub nr_res: u16,

    /// Reserved and required to be zero.
    pub resv: [u32; 3],
}

/// Clock selection for an io_uring instance.
/// Linux >= 6.12
#[repr(C)]
pub struct io_uring_clock_register {
    /// [`CLOCK_MONOTONIC`] or [`CLOCK_BOOTTIME`].
    pub clockid: u32,

    /// Reserved and required to be zero.
    pub __resv: [u32; 3],
}

/// Clone registered buffers from another io_uring instance.
/// Linux >= 6.12
#[repr(C)]
pub struct io_uring_clone_buffers {
    /// Source ring descriptor or registered-ring index.
    pub src_fd: u32,

    /// A combination of [`IORING_REGISTER_SRC_REGISTERED`]
    /// and [`IORING_REGISTER_DST_REPLACE`].
    pub flags: u32,

    /// First source buffer slot.
    /// Reserved and zero in earlier kernels.
    /// Linux >= 6.13
    pub src_off: u32,

    /// First destination buffer slot.
    /// Reserved and zero in earlier kernels.
    /// Linux >= 6.13
    pub dst_off: u32,

    /// Number of buffer slots to clone. Zero selects the entire source
    /// table and requires both offsets to be zero.
    /// Reserved and zero in earlier kernels.
    /// Linux >= 6.13
    pub nr: u32,

    /// Reserved and required to be zero.
    pub pad: [u32; 3],
}

/// One provided-buffer descriptor.
/// Linux >= 5.19
#[repr(C)]
pub struct io_uring_buf {
    /// Encoded buffer address.
    pub addr: u64,

    /// Buffer length in bytes.
    pub len: u32,

    /// Buffer identifier within its group.
    pub bid: u16,

    /// Reserved. Initialize to zero except in slot zero,
    /// where this field is the live [`io_uring_buf_ring::tail`].
    pub resv: u16,
}

/// Fixed header overlaid on a provided-buffer ring.
///
/// The first [`io_uring_buf`] begins at the same address as this header. Its
/// reserved field overlaps `tail`. Writing the whole entry would also
/// overwrite the tail. See [Provided buffers](crate::system_calls::io_uring_register#provided-buffers).
///
/// Linux >= 5.19
#[repr(C)]
pub struct io_uring_buf_ring {
    /// Overlaps slot zero's buffer address.
    pub resv1: u64,

    /// Overlaps slot zero's buffer length.
    pub resv2: u32,

    /// Overlaps slot zero's buffer identifier.
    pub resv3: u16,

    /// Publish initialized entries with a release store to the tail.
    pub tail: u16,
}

/// Register or unregister one provided-buffer ring.
/// Linux >= 5.19
#[repr(C)]
pub struct io_uring_buf_reg {
    /// Encoded address of caller-provided ring memory.
    pub ring_addr: u64,

    /// Number of entries in the provided-buffer ring.
    pub ring_entries: u32,

    /// Buffer group identifier.
    pub bgid: u16,

    /// [`IOU_PBUF_RING_MMAP`] and [`IOU_PBUF_RING_INC`]
    /// when registering. Set to zero when unregistering.
    /// Reserved and zero in earlier kernels.
    /// Linux >= 6.4
    pub flags: u16,

    /// Minimum bytes remaining in an incremental buffer to keep using it.
    /// When registering, a nonzero value requires [`IOU_PBUF_RING_INC`].
    /// Linux ignores this field when unregistering.
    /// Reserved and zero in earlier kernels.
    /// Linux >= 7.1
    pub min_left: u32,

    /// Reserved and required to be zero.
    pub resv: [u32; 5],
}

/// Returned status for one provided-buffer group.
/// Linux >= 6.8
#[repr(C)]
pub struct io_uring_buf_status {
    /// Buffer group identifier supplied by the caller.
    pub buf_group: u32,

    /// Current buffer-ring head returned by Linux.
    pub head: u32,

    /// Reserved and required to be zero.
    pub resv: [u32; 8],
}

/// Configure busy polling and select the NAPI tracking strategy.
/// Linux >= 6.13
pub const IO_URING_NAPI_REGISTER_OP: u8 = 0;
/// Add a NAPI identifier to the static set.
/// Linux >= 6.13
pub const IO_URING_NAPI_STATIC_ADD_ID: u8 = 1;
/// Remove a NAPI identifier from the static set.
/// Linux >= 6.13
pub const IO_URING_NAPI_STATIC_DEL_ID: u8 = 2;

/// Discover NAPI identifiers from the sockets used by the ring.
/// Linux >= 6.13
pub const IO_URING_NAPI_TRACKING_DYNAMIC: u32 = 0;
/// Busy poll the NAPI identifiers supplied by the caller.
/// Linux >= 6.13
pub const IO_URING_NAPI_TRACKING_STATIC: u32 = 1;
/// Returned when NAPI tracking is inactive.
/// Linux >= 6.13
pub const IO_URING_NAPI_TRACKING_INACTIVE: u32 = 255;

/// Network busy-poll registration settings.
/// Linux >= 6.9. The current layout dates to Linux 6.13.
#[repr(C)]
pub struct io_uring_napi {
    /// Busy-poll duration in microseconds.
    pub busy_poll_to: u32,

    /// Whether to prefer busy polling.
    pub prefer_busy_poll: u8,

    /// [`IO_URING_NAPI_REGISTER_OP`], [`IO_URING_NAPI_STATIC_ADD_ID`]
    /// or [`IO_URING_NAPI_STATIC_DEL_ID`].
    /// Reserved and zero in earlier kernels.
    /// Linux >= 6.13
    pub opcode: u8,

    /// Reserved and required to be zero. Linux 6.13 reduced this
    /// padding from three bytes to two to make room for `opcode`.
    pub pad: [u8; 2],

    /// Tracking strategy or NAPI ID selected by `opcode`.
    /// Reserved and zero in earlier kernels.
    /// Linux >= 6.13
    pub op_param: u32,

    /// Reserved and required to be zero. Linux 6.13 replaced the
    /// original 64-bit field with `op_param` and this 32-bit field.
    pub resv: u32,
}

/// Cancel all matching requests.
/// Linux >= 5.19
pub const IORING_ASYNC_CANCEL_ALL: u32 = 1 << 0;
/// Match requests by file.
/// Linux >= 5.19
pub const IORING_ASYNC_CANCEL_FD: u32 = 1 << 1;
/// Match any request.
/// Linux >= 5.19
pub const IORING_ASYNC_CANCEL_ANY: u32 = 1 << 2;
/// Interpret the descriptor for [`IORING_ASYNC_CANCEL_FD`] as a fixed-file index.
/// Linux >= 6.0
pub const IORING_ASYNC_CANCEL_FD_FIXED: u32 = 1 << 3;
/// Match the request's user data, including when using another key.
/// Linux >= 6.6
pub const IORING_ASYNC_CANCEL_USERDATA: u32 = 1 << 4;
/// Match requests by submission opcode.
/// Linux >= 6.6
pub const IORING_ASYNC_CANCEL_OP: u32 = 1 << 5;

/// Synchronous cancellation request.
/// Linux >= 6.0
#[repr(C)]
pub struct io_uring_sync_cancel_reg {
    /// Value to match against the request's user data.
    pub addr: u64,

    /// File descriptor or registered descriptor index.
    pub fd: i32,

    /// A bitmask of `IORING_ASYNC_CANCEL_*` flags.
    pub flags: u32,

    /// Relative timeout. Set both fields to −1 to wait indefinitely.
    pub timeout: __kernel_timespec,

    /// Submission operation to match with [`IORING_ASYNC_CANCEL_OP`].
    /// Reserved and zero in earlier kernels.
    /// Linux >= 6.6
    pub opcode: u8,

    /// Reserved and required to be zero.
    pub pad: [u8; 7],

    /// Reserved and required to be zero.
    pub pad2: [u64; 3],
}

/// Fixed-file slots available for direct allocation.
/// Linux >= 6.0
#[repr(C)]
pub struct io_uring_file_index_range {
    /// First fixed-file slot.
    pub off: u32,

    /// Number of slots in the half-open range.
    pub len: u32,

    /// Reserved and required to be zero.
    pub resv: u64,
}

// io_uring queries

/// Query the opcode counts and supported flags in [`io_uring_query_opcode`].
/// Linux >= 6.18
pub const IO_URING_QUERY_OPCODES: u32 = 0;
/// Query zero-copy receive capabilities in [`io_uring_query_zcrx`].
/// Linux >= 6.19
pub const IO_URING_QUERY_ZCRX: u32 = 1;
/// Query queue header requirements in [`io_uring_query_scq`].
/// Linux >= 6.19
pub const IO_URING_QUERY_SCQ: u32 = 2;
/// Query receive event capabilities in [`io_uring_query_zcrx_event`].
/// Linux >= 7.2
pub const IO_URING_QUERY_ZCRX_EVENT: u32 = 3;
/// Exclusive upper bound for query operations in this header.
/// Linux >= 7.2 for this value.
pub const __IO_URING_QUERY_MAX: u32 = 4;

/// One entry in the linked list supplied to [`IORING_REGISTER_QUERY`].
/// Check `result` in every entry even when the system call succeeds.
/// Linux >= 6.18
#[repr(C)]
pub struct io_uring_query_hdr {
    /// Encoded address of the next header, or zero for the last entry.
    pub next_entry: u64,

    /// Encoded address of the readable and writable query payload.
    pub query_data: u64,

    /// An `IO_URING_QUERY_*` operation.
    pub query_op: u32,

    /// Payload capacity in bytes on input. Linux writes back the number of
    /// result bytes that fit.
    pub size: u32,

    /// Initialize to zero. Linux writes zero or a negative error number.
    pub result: i32,

    /// Reserved and required to be zero.
    pub __resv: [u32; 3],
}

/// Opcode counts and flag masks returned by [`IO_URING_QUERY_OPCODES`].
/// Linux >= 6.18
#[repr(C)]
pub struct io_uring_query_opcode {
    /// Number of submission opcodes known to Linux.
    pub nr_request_opcodes: u32,

    /// Number of registration opcodes known to Linux.
    pub nr_register_opcodes: u32,

    /// Supported `IORING_FEAT_*` bits.
    pub feature_flags: u64,

    /// Supported `IORING_SETUP_*` bits.
    pub ring_setup_flags: u64,

    /// Supported `IORING_ENTER_*` bits.
    pub enter_flags: u64,

    /// Supported `IOSQE_*` bits.
    pub sqe_flags: u64,

    /// Number of query operations known to Linux.
    pub nr_query_opcodes: u32,

    /// Padding. Linux returns zero.
    pub __pad: u32,
}

/// Zero-copy receive capabilities returned by [`IO_URING_QUERY_ZCRX`].
/// Linux >= 6.19
#[repr(C)]
pub struct io_uring_query_zcrx {
    /// Supported `ZCRX_REG_*` bits.
    pub register_flags: u64,

    /// Supported `IORING_ZCRX_AREA_*` bits.
    pub area_flags: u64,

    /// Number of receive queue control operations.
    pub nr_ctrl_opcodes: u32,

    /// Supported `ZCRX_FEATURE_*` bits.
    /// Linux >= 7.0. Reserved in 6.19.
    pub features: u32,

    /// Refill queue header size in bytes.
    pub rq_hdr_size: u32,

    /// Required header alignment in bytes.
    pub rq_hdr_alignment: u32,

    /// Reserved. Linux returns zero.
    pub __resv2: u64,
}

/// Requirements for the combined submission and completion queue header.
/// Linux >= 6.19
#[repr(C)]
pub struct io_uring_query_scq {
    /// Header size in bytes.
    pub hdr_size: u64,

    /// Required alignment in bytes.
    pub hdr_alignment: u64,
}

/// Receive event capabilities returned by [`IO_URING_QUERY_ZCRX_EVENT`].
/// Linux >= 7.2
#[repr(C)]
pub struct io_uring_query_zcrx_event {
    /// Bitmask of supported receive event types.
    pub event_flags: u32,

    /// Size of [`zcrx_stats`] in bytes.
    pub stats_size: u32,

    /// Required alignment of [`zcrx_event_desc::stats_offset`] in bytes.
    pub stats_off_alignment: u32,

    /// Reserved. Linux returns zero.
    pub __resv1: u32,

    /// Reserved. Linux returns zero.
    pub __resv2: [u64; 4],
}

// Zero-copy receive

/// Position of the area identifier in a receive buffer offset.
/// Linux >= 6.15
pub const IORING_ZCRX_AREA_SHIFT: u32 = 48;
/// Bits of a receive buffer offset occupied by the area identifier.
/// Linux >= 6.15
pub const IORING_ZCRX_AREA_MASK: u64 = u64::MAX << IORING_ZCRX_AREA_SHIFT;
/// Use a DMA buffer for the receive area.
/// Linux >= 6.16
pub const IORING_ZCRX_AREA_DMABUF: u32 = 1;

/// One entry in the zero-copy receive refill queue.
/// Linux >= 6.15
#[repr(C)]
pub struct io_uring_zcrx_rqe {
    /// Offset from the receive completion, including its area token.
    pub off: u64,

    /// Buffer length in bytes. Linux currently uses the offset to locate the buffer.
    pub len: u32,

    /// Padding. Set to zero.
    pub __pad: u32,
}

/// Additional data following a zero-copy receive completion.
/// Linux >= 6.15
#[repr(C)]
pub struct io_uring_zcrx_cqe {
    /// Byte offset in the receive area combined with its area token.
    pub off: u64,

    /// Padding.
    pub __pad: u64,
}

/// Byte offsets from the start of the receive refill queue region.
/// Linux >= 6.15
#[repr(C)]
pub struct io_uring_zcrx_offsets {
    /// Head published by Linux.
    pub head: u32,

    /// Tail published by the caller.
    pub tail: u32,

    /// Beginning of the [`io_uring_zcrx_rqe`] array.
    pub rqes: u32,

    /// Reserved. Initialize to zero.
    pub __resv2: u32,

    /// Reserved. Initialize to zero.
    pub __resv: [u64; 2],
}

/// Memory in which to receive data. Linux returns a token for this area.
/// Linux >= 6.15
#[repr(C)]
pub struct io_uring_zcrx_area_reg {
    /// Page-aligned user address, or zero for a DMA buffer.
    pub addr: u64,

    /// Length in bytes, a nonzero multiple of the page size.
    /// For a DMA buffer, this must equal the size of the entire DMA mapping.
    pub len: u64,

    /// Zero on input. Linux returns the high bits of offsets into this area.
    pub rq_area_token: u64,

    /// Zero or [`IORING_ZCRX_AREA_DMABUF`].
    pub flags: u32,

    /// DMA buffer descriptor, or zero for user memory.
    /// Reserved and set to zero in earlier kernels.
    /// Linux >= 6.16
    pub dmabuf_fd: u32,

    /// Reserved and required to be zero.
    pub __resv2: [u64; 2],
}

/// Import a queue from a descriptor returned by [`ZCRX_CTRL_EXPORT`].
/// Linux >= 6.19
pub const ZCRX_REG_IMPORT: u32 = 1;
/// Use a queue without a network device. Linux copies all received data.
/// Linux >= 7.1
pub const ZCRX_REG_NODEV: u32 = 2;
/// Linux supports requesting a receive buffer size.
/// Linux >= 7.0
pub const ZCRX_FEATURE_RX_PAGE_SIZE: u32 = 1 << 0;
/// Linux supports receive queue event notifications.
/// Linux >= 7.2
pub const ZCRX_FEATURE_EVENT: u32 = 1 << 1;

/// Argument and result of [`IORING_REGISTER_ZCRX_IFQ`].
/// Linux >= 6.15
#[repr(C)]
pub struct io_uring_zcrx_ifq_reg {
    /// Network interface index, or the exported descriptor for [`ZCRX_REG_IMPORT`].
    pub if_idx: u32,

    /// Receive queue index on the interface.
    pub if_rxq: u32,

    /// Request a nonzero number of refill entries for a new queue.
    /// Linux writes back the actual count. Leave zero with [`ZCRX_REG_IMPORT`].
    pub rq_entries: u32,

    /// Zero, [`ZCRX_REG_IMPORT`] or [`ZCRX_REG_NODEV`].
    pub flags: u32,

    /// Encoded address of an input/output [`io_uring_zcrx_area_reg`].
    pub area_ptr: u64,

    /// Encoded address of an input/output [`io_uring_region_desc`] for the refill queue.
    pub region_ptr: u64,

    /// Layout returned by Linux.
    pub offsets: io_uring_zcrx_offsets,

    /// Zero on input. Linux returns the identifier for [`zcrx_ctrl`].
    pub zcrx_id: u32,

    /// Requested and actual receive buffer size in bytes for a new queue.
    /// Zero requests the default.
    /// With [`ZCRX_REG_NODEV`], only zero or the page size is accepted.
    /// Reserved and set to zero in earlier kernels.
    /// Linux >= 7.0
    pub rx_buf_len: u32,

    /// Encoded address of an optional [`zcrx_event_desc`].
    /// Reserved and set to zero in earlier kernels.
    /// Linux >= 7.2
    pub event_desc: u64,

    /// Reserved and required to be zero.
    pub __resv: [u64; 2],
}

/// Linux could not allocate a receive buffer.
/// Linux >= 7.2
pub const ZCRX_EVENT_ALLOC_FAIL: u32 = 0;
/// Linux copied received data.
/// Linux >= 7.2
pub const ZCRX_EVENT_COPY: u32 = 1;
/// Exclusive upper bound for receive event numbers.
/// Linux >= 7.2
pub const __ZCRX_EVENT_TYPE_LAST: u32 = 2;
/// Maintain [`zcrx_stats`] in the refill queue region.
/// Linux >= 7.2
pub const ZCRX_EVENT_DESC_FLAG_STATS: u32 = 1 << 0;

/// Counters maintained by Linux in the receive refill queue region.
/// Linux >= 7.2
#[repr(C)]
pub struct zcrx_stats {
    /// Number of receive completions that required a copy.
    pub copy_count: u64,

    /// Total bytes copied.
    pub copy_bytes: u64,
}

/// Receive event notifications and optional counters.
/// Linux >= 7.2
#[repr(C)]
pub struct zcrx_event_desc {
    /// Value returned in each event completion.
    pub user_data: u64,

    /// Bitmask with bit `n` set to request event number `n`.
    pub type_mask: u32,

    /// Zero or [`ZCRX_EVENT_DESC_FLAG_STATS`].
    pub flags: u32,

    /// Byte offset of [`zcrx_stats`] in the refill queue region, or zero without counters.
    pub stats_offset: u64,

    /// Reserved and required to be zero.
    pub __resv2: [u64; 9],
}

/// Consume pending refill entries.
/// Linux >= 6.19
pub const ZCRX_CTRL_FLUSH_RQ: u32 = 0;
/// Obtain a descriptor for the queue.
/// Linux >= 6.19
pub const ZCRX_CTRL_EXPORT: u32 = 1;
/// Rearm one receive notification after it fires.
/// Linux >= 7.2
pub const ZCRX_CTRL_ARM_EVENT: u32 = 2;
/// Register another receive area.
/// Linux >= 7.3
pub const ZCRX_CTRL_ADD_AREA: u32 = 3;
/// Exclusive upper bound for receive queue control operations.
/// Linux >= 7.3 for this value.
pub const __ZCRX_CTRL_LAST: u32 = 4;

/// Argument for [`ZCRX_CTRL_FLUSH_RQ`].
/// Linux >= 6.19
#[derive(Clone, Copy)]
#[repr(C)]
pub struct zcrx_ctrl_flush_rq {
    /// Reserved and required to be zero.
    pub __resv: [u64; 6],
}

/// Result of [`ZCRX_CTRL_EXPORT`]. Zero the entire record before calling.
/// Linux >= 6.19
#[derive(Clone, Copy)]
#[repr(C)]
pub struct zcrx_ctrl_export {
    /// New descriptor returned by Linux.
    pub zcrx_fd: u32,

    /// Reserved and required to be zero.
    pub __resv1: [u32; 11],
}

/// Argument for [`ZCRX_CTRL_ARM_EVENT`].
/// Linux >= 7.2
#[derive(Clone, Copy)]
#[repr(C)]
pub struct zcrx_ctrl_arm_event {
    /// Event number, either [`ZCRX_EVENT_ALLOC_FAIL`] or [`ZCRX_EVENT_COPY`].
    pub event_type: u32,

    /// Reserved and required to be zero.
    pub __resv: [u32; 11],
}

/// Argument for [`ZCRX_CTRL_ADD_AREA`].
/// Linux >= 7.3
#[derive(Clone, Copy)]
#[repr(C)]
pub struct zcrx_ctrl_add_area {
    /// Encoded address of an input/output [`io_uring_zcrx_area_reg`].
    pub area_ptr: u64,

    /// Reserved and required to be zero.
    pub __resv: [u64; 5],
}

/// The anonymous union in [`zcrx_ctrl`]. Each member occupies 48 bytes.
/// Linux >= 6.19
#[repr(C)]
pub union zcrx_ctrl_arg {
    /// [`ZCRX_CTRL_EXPORT`]
    pub zc_export: zcrx_ctrl_export,

    /// [`ZCRX_CTRL_FLUSH_RQ`]
    pub zc_flush: zcrx_ctrl_flush_rq,

    /// [`ZCRX_CTRL_ARM_EVENT`] since Linux 7.2.
    pub zc_arm_event: zcrx_ctrl_arm_event,

    /// [`ZCRX_CTRL_ADD_AREA`] since Linux 7.3.
    pub zc_area: zcrx_ctrl_add_area,
}

/// Control a registered zero-copy receive queue with [`IORING_REGISTER_ZCRX_CTRL`].
/// Linux >= 6.19
#[repr(C)]
pub struct zcrx_ctrl {
    /// Identifier returned in [`io_uring_zcrx_ifq_reg::zcrx_id`].
    pub zcrx_id: u32,

    /// A `ZCRX_CTRL_*` operation.
    pub op: u32,

    /// Reserved and required to be zero.
    pub __resv: [u64; 2],

    /// Operation-specific argument and result.
    pub arg: zcrx_ctrl_arg,
}

// io_uring filters

/// Install an io_uring filter.
/// Linux >= 7.0
pub const IO_URING_BPF_CMD_FILTER: u16 = 1;
/// Deny submission opcodes that would otherwise have no filter.
/// Linux >= 7.0
pub const IO_URING_BPF_FILTER_DENY_REST: u32 = 1;
/// Require an exact match for the size of the operation-specific data.
/// Linux >= 7.0
pub const IO_URING_BPF_FILTER_SZ_STRICT: u32 = 2;

/// One classic BPF instruction.
/// Linux >= 2.1.75
#[repr(C)]
pub struct sock_filter {
    /// Instruction code.
    pub code: u16,

    /// Instructions to skip when the condition is true.
    pub jt: u8,

    /// Instructions to skip when the condition is false.
    pub jf: u8,

    /// Immediate operand.
    pub k: u32,
}

/// Filter for one submission opcode.
/// Linux >= 7.0
#[repr(C)]
pub struct io_uring_bpf_filter {
    /// An `IORING_OP_*` opcode.
    pub opcode: u32,

    /// A combination of [`IO_URING_BPF_FILTER_DENY_REST`]
    /// and [`IO_URING_BPF_FILTER_SZ_STRICT`].
    pub flags: u32,

    /// Number of instructions.
    pub filter_len: u32,

    /// Expected size of the operation-specific data in bytes.
    /// Linux writes back the actual size.
    pub pdu_size: u8,

    /// Reserved and required to be zero.
    pub resv: [u8; 3],

    /// Encoded address of `filter_len` consecutive [`sock_filter`] instructions.
    pub filter_ptr: u64,

    /// Reserved and required to be zero.
    pub resv2: [u64; 5],
}

/// Argument of [`IORING_REGISTER_BPF_FILTER`].
/// Linux >= 7.0
#[repr(C)]
pub struct io_uring_bpf {
    /// Set to [`IO_URING_BPF_CMD_FILTER`].
    pub cmd_type: u16,

    /// Linux currently requires zero.
    pub cmd_flags: u16,

    /// Reserved and required to be zero.
    pub resv: u32,

    /// Filter to install and size information returned by Linux.
    pub filter: io_uring_bpf_filter,
}

/// Socket creation arguments in [`io_uring_bpf_ctx`].
/// Linux >= 7.0
#[derive(Clone, Copy)]
#[repr(C)]
pub struct io_uring_bpf_socket {
    /// Address family.
    pub family: u32,

    /// Socket type and flags.
    pub r#type: u32,

    /// Protocol number.
    pub protocol: u32,
}

/// File opening arguments in [`io_uring_bpf_ctx`].
/// Linux >= 7.0
#[derive(Clone, Copy)]
#[repr(C)]
pub struct io_uring_bpf_open {
    /// Open flags.
    pub flags: u64,

    /// File creation mode.
    pub mode: u64,

    /// Path resolution flags.
    pub resolve: u64,
}

/// Connection arguments in [`io_uring_bpf_ctx`].
/// Linux clears fields absent from the supplied socket address.
/// Linux >= 7.2
#[derive(Clone, Copy)]
#[repr(C)]
pub struct io_uring_bpf_connect {
    /// Address family.
    pub family: u32,

    /// Port in network byte order.
    pub port: u16,

    /// Padding.
    pub pad: [u8; 2],

    /// IPv6 address, or the IPv4 address in the first four bytes, in network byte order.
    pub addr: [u8; 16],
}

/// Operation-specific part of [`io_uring_bpf_ctx`].
/// Linux >= 7.0
#[repr(C)]
pub union io_uring_bpf_data {
    /// Socket creation.
    pub socket: io_uring_bpf_socket,

    /// File opening.
    pub open: io_uring_bpf_open,

    /// Socket connection since Linux 7.2.
    pub connect: io_uring_bpf_connect,
}

/// Layout of the context Linux supplies to an io_uring filter.
/// The filter can read aligned 32-bit words from this record.
/// Linux >= 7.0
#[repr(C)]
pub struct io_uring_bpf_ctx {
    /// Request identifier.
    pub user_data: u64,

    /// Submission opcode.
    pub opcode: u8,

    /// Submission flags.
    pub sqe_flags: u8,

    /// Number of bytes of operation-specific data.
    pub pdu_size: u8,

    /// Padding.
    pub pad: [u8; 5],

    /// Arguments selected by `opcode`.
    pub data: io_uring_bpf_data,
}
