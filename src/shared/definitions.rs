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

// File access modes, passed in the flags argument
// to all of the open system calls.

/// Open for reading only
/// Linux >= 0.01
pub const O_RDONLY: i32 = 0;

/// Open for writing only
/// Linux >= 0.01
pub const O_WRONLY: i32 = 1;

/// Open for reading and writing
/// Linux >= 0.01
pub const O_RDWR: i32 = 2;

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
/// With `IORING_RSRC_UPDATE_EXTENDED`, `IORING_REGISTER_BUFFERS_UPDATE`
/// accepts an array of typed `io_uring_regbuf_desc` structures.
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
