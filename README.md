# xmip-core-transport-dhcp

The Dynamic Host Configuration Protocol (DHCP, RFC 2131) over the User Datagram Protocol (UDP): one client message, a discover, request, release or inform, is one Stream of its options. A Receive Location listens, `0.0.0.0:67` the server port, and is the earliest sight of a device on a network; a Send Location answers a transaction, offering, acknowledging or refusing a lease that Xmip's processing decided. A technology of [xmip-core-transport](https://github.com/xmip-io/xmip-core-transport).

The Stream is text, as this technology declares (ADR-0038): one UTF-8 `name=value` line per option. A send whose bytes are not UTF-8, or a line that is not an option, is refused with the reason; an option value that is not text is written as `0x` hex. The origin URI carries what the fixed fields and option 53 knew, `dhcp://peer?xid=0x3903f326&type=discover&mac=aa:bb:cc:dd:ee:ff&hostname=printer-7`.

A Send Location's target is its whole address, `dhcp://host:port?xid=…&mac=…`, which a send reads the transaction it answers from (`Configured::own_target`), the port 68 at the client or 67 at a relay. `xid` and `mac` name the transaction and are required, `xid`'s `0x` number read by `codec::hex::prefixed_number`, which refuses a sign; `type` is `ack` unless named, `yiaddr` the address offered, and `server` sets both `siaddr` and option 54. A bare `host:port` answers nothing and is refused.

Sends share one kept socket per address family (`transport::sender::Sender`). A Receive Location's open binds its socket and keeps it (`transport::kept::Kept`).

## Acknowledgement

Acceptance is at most once (`AT_MOST_ONCE`). A client message is a datagram, and what answers it, an offer, an ack or a nak, is a Message's to send through a Send Location, not this receive's to defer; a release is answered by nobody. A client that hears nothing sends a discover or a request again on DHCP's own schedule, which is not a verdict. Each message arrives whole.

## Security

- **The wire.** In the clear, both ways: UDP datagrams.
- **What it presents.** Nothing. A Location naming a secret is refused as its node starts.
- **Not spoken yet.** RFC 3118's authentication of DHCP messages (open problem 278).

## The declaration

`src/declaration.rs` declares the settings and the scheme `dhcp`, which `Configured` reads; the crate builds with its `declaration` feature alone, as the capability's guide says: [The declaration](https://github.com/xmip-io/xmip-core-transport/blob/main/doc/adding-a-transport.md#the-declaration).

| setting | side | default | what it sets |
| --- | --- | --- | --- |
| `timeout` | receive | optional | a receive's wait for a client's message, unbounded by default |

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
