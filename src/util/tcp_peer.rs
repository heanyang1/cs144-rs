//! A TCPPeer: a TCPSender and a TCPReceiver glued into a single connection
//! that exchanges combined `TCPMessage`s. (Port of `util/tcp_peer.hh`.)

use crate::byte_stream::{ByteStream, Reader, Writer};
use crate::debug;
use crate::reassembler::Reassembler;
use crate::tcp_receiver::TCPReceiver;
use crate::tcp_sender::TCPSender;
use crate::util::tcp_config::TCPConfig;
use crate::util::tcp_messages::TCPSenderMessage;
use crate::util::tcp_segment::TCPMessage;

/// A complete TCP connection: the send half (`TCPSender` over an outbound
/// `ByteStream`) and the receive half (`TCPReceiver` over an inbound
/// `ByteStream`), exchanging `TCPMessage`s that carry both the sender half
/// (seqno/SYN/payload/FIN) and receiver half (ackno/window) of the wire
/// format.
pub struct TCPPeer {
    cfg: TCPConfig,
    sender: TCPSender,
    receiver: TCPReceiver,
    need_send: bool,
    linger_after_streams_finish: bool,
    cumulative_time: u64,
    time_of_last_receipt: u64,
}

impl TCPPeer {
    pub fn new(cfg: TCPConfig) -> TCPPeer {
        let sender = TCPSender::new(
            ByteStream::new(cfg.send_capacity),
            cfg.isn,
            cfg.rt_timeout as u64,
        );
        let receiver = TCPReceiver::new(Reassembler::new(ByteStream::new(cfg.recv_capacity)));
        TCPPeer {
            cfg,
            sender,
            receiver,
            need_send: false,
            linger_after_streams_finish: true,
            cumulative_time: 0,
            time_of_last_receipt: 0,
        }
    }

    /// Writer for the outbound (application-to-network) byte stream.
    pub fn outbound_writer(&mut self) -> &mut ByteStream {
        self.sender.stream_mut()
    }

    /// Reader for the inbound (network-to-application) byte stream.
    pub fn inbound_reader(&mut self) -> &mut ByteStream {
        self.receiver.stream_mut()
    }

    /// Passthrough to the sender.
    pub fn push(&mut self, transmit: &dyn Fn(TCPMessage)) {
        let Self {
            sender,
            receiver,
            need_send,
            ..
        } = self;
        let mut tx = |msg: TCPSenderMessage| {
            transmit(TCPMessage {
                sender: msg,
                receiver: receiver.send(),
            });
            *need_send = false;
        };
        sender.push(&mut tx);
    }

    /// Passthrough to the sender, accumulating connection time.
    pub fn tick(&mut self, ms_since_last_tick: u64, transmit: &dyn Fn(TCPMessage)) {
        self.cumulative_time += ms_since_last_tick;
        let Self {
            sender,
            receiver,
            need_send,
            ..
        } = self;
        let mut tx = |msg: TCPSenderMessage| {
            transmit(TCPMessage {
                sender: msg,
                receiver: receiver.send(),
            });
            *need_send = false;
        };
        sender.tick(ms_since_last_tick, &mut tx);
    }

    /// Has the receiver produced an acknowledgment number yet?
    pub fn has_ackno(&self) -> bool {
        self.receiver.send().ackno.is_some()
    }

    /// Is the peer still active?
    pub fn active(&self) -> bool {
        let any_errors =
            self.receiver.reassembler().stream().has_error() || self.sender.stream().has_error();
        let sender_active = self.sender.sequence_numbers_in_flight() > 0
            || !Reader::is_finished(self.sender.reader());
        let receiver_active = !Writer::is_closed(self.receiver.writer());
        let lingering = self.linger_after_streams_finish
            && self.cumulative_time
                < self.time_of_last_receipt + 10 * (self.cfg.rt_timeout as u64);

        !any_errors && (sender_active || receiver_active || lingering)
    }

    /// Receive a message from the wire (the network interface's already-
    /// unwrapped combination of a sender and receiver half).
    pub fn receive(&mut self, msg: TCPMessage, transmit: &dyn Fn(TCPMessage)) {
        if !self.active() {
            return;
        }

        // record time in case this peer has to linger after streams finish
        self.time_of_last_receipt = self.cumulative_time;

        // if the sender half occupies a sequence number, make sure to reply
        self.need_send |= msg.sender.sequence_length() > 0;

        // if the sender half is a "keep-alive" (with intentionally invalid
        // seqno), make sure to reply
        let our_ackno = self.receiver.send().ackno;
        self.need_send |= matches!(&our_ackno, Some(a) if msg.sender.seqno + 1 == *a);

        // give the halves to the receiver and sender respectively
        self.receiver.receive(msg.sender);
        self.sender.receive(msg.receiver);

        // send the reply if needed (the ackno may have advanced, or the
        // sender may have new data)
        {
            let Self {
                sender,
                receiver,
                need_send,
                ..
            } = self;
            let need_send_now = *need_send || {
                let mut pushed = false;
                let mut tx = |msg: TCPSenderMessage| {
                    transmit(TCPMessage {
                        sender: msg,
                        receiver: receiver.send(),
                    });
                    pushed = true;
                };
                sender.push(&mut tx);
                pushed
            };
            if need_send_now {
                let tx = |msg: TCPSenderMessage| {
                    transmit(TCPMessage {
                        sender: msg,
                        receiver: receiver.send(),
                    });
                };
                tx(sender.make_empty_message());
            }
            *need_send = false;
        }

        // did the inbound stream finish before the outbound stream? if so,
        // no need to linger after the streams finish
        if Writer::is_closed(self.receiver.writer())
            && !Reader::is_finished(self.sender.reader())
        {
            self.linger_after_streams_finish = false;
        }
    }

    /// Testing interface: the receive half.
    pub fn receiver(&self) -> &TCPReceiver {
        &self.receiver
    }

    /// Testing interface: the send half.
    pub fn sender(&self) -> &TCPSender {
        &self.sender
    }
}

// keep the debug import referenced even if debugging is temporarily removed
#[allow(unused)]
fn _debug_used() {
    debug!("tcpeer");
}
