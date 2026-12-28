use crate::calls::PhoneCallDto;
use crate::message_types::{ChatDto, MessageDto};

/// In-memory origin evidence. Reordering or replay must not synthesize it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdatePacketOrigin {
    AuthenticatedUnsolicited {
        authenticated_at: std::time::Instant,
        /// Earliest userspace observation of bytes of this frame.
        first_observed_at: Option<std::time::Instant>,
    },
    RpcResponse,
    Retransmitted,
    Unspecified,
}

pub struct UpdatePacket {
    pub body: Vec<u8>,
    pub origin: UpdatePacketOrigin,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CloudDraft {
    pub chat_id: i64,
    pub thread_id: i32,
    pub text: String,
    pub entities_json: Option<String>,
    pub reply_to_message_id: i32,
    pub date: i32,
    pub no_webpage: bool,
    pub has_unsupported_content: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<Box<CloudRichDraft>>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CloudRichDraft {
    /// API layer that encoded this boxed Telegram RichMessage document.
    pub layer: u32,
    pub tl: Vec<u8>,
}

impl CloudRichDraft {
    pub fn decode(&self) -> Result<mono_proto::latest::api::RichMessage, crate::MtprotoError> {
        use mono_proto::codec::{Decoder, Limits, TlDecode};
        use mono_proto::latest::api::RichMessage;

        if self.layer != mono_proto::LATEST_API_LAYER {
            return Err(crate::MtprotoError::Message(
                "unsupported rich draft layer".into(),
            ));
        }
        let codec_error = |error: mono_proto::codec::Error| {
            crate::MtprotoError::Message(format!("invalid rich draft: {error}"))
        };
        let mut decoder = Decoder::new(&self.tl, Limits::default()).map_err(codec_error)?;
        let document = RichMessage::decode(&mut decoder).map_err(codec_error)?;
        decoder.finish().map_err(codec_error)?;
        Ok(document)
    }
}

impl CloudDraft {
    pub fn is_text_composer_compatible(&self) -> bool {
        !self.has_unsupported_content && self.rich_message.is_none()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScheduledMessageDto {
    pub message: MessageDto,
    #[serde(default = "unsupported_by_default")]
    pub has_unsupported_content: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum OutgoingMessageResult {
    Sent { message: MessageDto },
    Scheduled { message: ScheduledMessageDto },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum UpdateEventDto {
    PollChanged {
        poll_id: i64,
    },
    ChatsChanged,
    /// Telegram discarded the previous update window for this channel.
    ChannelHistoryLost {
        chat_id: i64,
    },
    MessagePinsChanged {
        chat_id: i64,
    },
    DialogPinsChanged {
        folder_id: i32,
    },
    FoldersChanged,
    DraftChanged {
        draft: CloudDraft,
    },
    OutgoingMessageAcknowledged {
        random_id: i64,
        result: OutgoingMessageResult,
    },
    ScheduledMessageChanged {
        message: ScheduledMessageDto,
    },
    ScheduledMessagesDeleted {
        chat_id: i64,
        message_ids: Vec<i32>,
        sent_message_ids: Option<Vec<i32>>,
    },
    NewMessage {
        message: MessageDto,
    },
    MessageContentInvalidated {
        chat_id: i64,
        message_id: i32,
    },
    MessageEdited {
        message: MessageDto,
    },
    MessagesDeleted {
        chat_id: Option<i64>,
        message_ids: Vec<i32>,
    },
    PeerTyping {
        chat_id: i64,
        user_id: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thread_id: Option<i32>,
        typing: bool,
        action: String,
    },
    PeerStatus {
        user_id: i64,
        status: Option<String>,
        status_at: Option<i64>,
    },
    PeerEmojiStatus {
        user_id: i64,
        document_id: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until: Option<i64>,
    },
    PeerDisplayNameChanged {
        user_id: i64,
        /// Present only with full non-contact evidence from the same response.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
    },
    ReadInbox {
        chat_id: i64,
        max_id: i32,
        still_unread: i32,
    },
    ReadOutbox {
        chat_id: i64,
        max_id: i32,
    },
    SavedGifsChanged,
    MessageReactions {
        chat_id: i64,
        message_id: i32,
        reactions_json: String,
    },
    DiscussionInbox {
        channel_id: i64,
        top_message_id: i32,
        read_max_id: i32,
    },
    /// Dialog rows from a lazy `messages.getPeerDialogs` batch. Not a full chat refresh.
    DialogsPatched {
        chats: Vec<ChatDto>,
    },
    /// Edge-triggered catch-up signal. True while difference or channel recovery is in flight.
    SyncState {
        is_syncing: bool,
    },
    Ignored {
        kind: String,
    },
    FolderChanged {
        id: i32,
        folder: Option<crate::dto::FolderDto>,
    },
    FolderOrderChanged {
        order: Vec<i32>,
    },
    /// Live-only `updatePhoneCall`; never journaled or replayed.
    PhoneCallChanged {
        call: PhoneCallDto,
    },
    /// Live-only `updatePhoneCallSignalingData`; never journaled or replayed.
    PhoneCallSignalingData {
        phone_call_id: i64,
        data: Vec<u8>,
    },
    /// `updateEncryption`: secret chat handshake state changed.
    SecretChatChanged {
        chat: SecretChatDto,
    },
    /// `updateNewEncryptedMessage`: raw encrypted payload, qts already applied.
    SecretMessageReceived {
        message: SecretEncryptedMessageDto,
    },
    /// `updateEncryptedChatTyping`.
    SecretChatTyping {
        chat_id: i32,
    },
    /// `updateEncryptedMessagesRead`.
    SecretMessagesRead {
        chat_id: i32,
        max_date: i32,
    },
}

/// Wire state of one secret chat (`encryptedChat*` constructors).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SecretChatDto {
    pub id: i32,
    pub access_hash: i64,
    /// empty, waiting, requested, active, or discarded.
    pub state: String,
    pub admin_id: i64,
    pub participant_id: i64,
    pub date: i32,
    /// Peer DH public value: `g_a` when requested, `g_a_or_b` when active.
    pub g_a_or_b: Vec<u8>,
    pub key_fingerprint: i64,
    pub history_deleted: bool,
}

/// Raw `encryptedMessage` payload; decryption is the app layer's job.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SecretEncryptedMessageDto {
    pub random_id: i64,
    pub chat_id: i32,
    pub date: i32,
    pub bytes: Vec<u8>,
    /// Encrypted file id when a file is attached, else 0.
    pub file_id: i64,
    /// `encryptedFile.access_hash` for `inputEncryptedFileLocation`.
    #[serde(default)]
    pub file_access_hash: i64,
    /// `encryptedFile.size` (encrypted, padded length).
    #[serde(default)]
    pub file_size: i64,
    /// `encryptedFile.dc_id` holding the encrypted file.
    #[serde(default)]
    pub file_dc_id: i32,
    /// `encryptedFile.key_fingerprint` (md5(key+iv) xor halves).
    #[serde(default)]
    pub file_key_fingerprint: i32,
}

/// Durable metadata update carried in `UpdateEventDto::Ignored`.
pub const STICKER_CATALOG_CHANGED: &str = "sticker_catalog_changed";

fn unsupported_by_default() -> bool {
    true
}

/// Map a wire `encryptedChat*` constructor to its DTO.
pub fn secret_chat_dto(chat: &mono_proto::latest::api::EncryptedChat) -> SecretChatDto {
    use mono_proto::latest::api::EncryptedChat;
    match chat {
        EncryptedChat::EncryptedChatEmpty(c) => SecretChatDto {
            id: c.id,
            access_hash: 0,
            state: "empty".into(),
            admin_id: 0,
            participant_id: 0,
            date: 0,
            g_a_or_b: Vec::new(),
            key_fingerprint: 0,
            history_deleted: false,
        },
        EncryptedChat::EncryptedChatWaiting(c) => SecretChatDto {
            id: c.id,
            access_hash: c.access_hash,
            state: "waiting".into(),
            admin_id: c.admin_id,
            participant_id: c.participant_id,
            date: c.date,
            g_a_or_b: Vec::new(),
            key_fingerprint: 0,
            history_deleted: false,
        },
        EncryptedChat::EncryptedChatRequested(c) => SecretChatDto {
            id: c.id,
            access_hash: c.access_hash,
            state: "requested".into(),
            admin_id: c.admin_id,
            participant_id: c.participant_id,
            date: c.date,
            g_a_or_b: c.g_a.clone(),
            key_fingerprint: 0,
            history_deleted: false,
        },
        EncryptedChat::EncryptedChat(c) => SecretChatDto {
            id: c.id,
            access_hash: c.access_hash,
            state: "active".into(),
            admin_id: c.admin_id,
            participant_id: c.participant_id,
            date: c.date,
            g_a_or_b: c.g_a_or_b.clone(),
            key_fingerprint: c.key_fingerprint,
            history_deleted: false,
        },
        EncryptedChat::EncryptedChatDiscarded(c) => SecretChatDto {
            id: c.id,
            access_hash: 0,
            state: "discarded".into(),
            admin_id: 0,
            participant_id: 0,
            date: 0,
            g_a_or_b: Vec::new(),
            key_fingerprint: 0,
            history_deleted: c.history_deleted.is_some(),
        },
    }
}

pub fn secret_message_dto(
    message: &mono_proto::latest::api::EncryptedMessage,
) -> SecretEncryptedMessageDto {
    use mono_proto::latest::api::{EncryptedFile, EncryptedMessage};
    match message {
        EncryptedMessage::EncryptedMessage(m) => {
            let (file_id, file_access_hash, file_size, file_dc_id, file_key_fingerprint) =
                match m.file.as_ref() {
                    EncryptedFile::EncryptedFile(f) => (
                        f.id,
                        f.access_hash,
                        f.size,
                        f.dc_id,
                        f.key_fingerprint,
                    ),
                    EncryptedFile::EncryptedFileEmpty(_) => (0, 0, 0, 0, 0),
                };
            SecretEncryptedMessageDto {
                random_id: m.random_id,
                chat_id: m.chat_id,
                date: m.date,
                bytes: m.bytes.clone(),
                file_id,
                file_access_hash,
                file_size,
                file_dc_id,
                file_key_fingerprint,
            }
        }
        EncryptedMessage::EncryptedMessageService(m) => {
            SecretEncryptedMessageDto {
                random_id: m.random_id,
                chat_id: m.chat_id,
                date: m.date,
                bytes: m.bytes.clone(),
                file_id: 0,
                file_access_hash: 0,
                file_size: 0,
                file_dc_id: 0,
                file_key_fingerprint: 0,
            }
        }
    }
}
