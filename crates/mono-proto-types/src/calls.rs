//! `phone.*` call state shared by live update events and RPC responses.
//! https://core.telegram.org/api/calls
//!
//! DH values (`g_a_hash`, `g_b`, `g_a_or_b`) and connection credentials cross
//! this boundary as bytes; nothing here logs them.

use mono_proto::latest::api::{
    DataJson, PhoneCall, PhoneCallDiscardReason, PhoneCallProtocol, PhoneConnection,
};

use crate::peers::{vector_boxed_items, vector_items};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CallProtocolDto {
    pub udp_p2p: bool,
    pub udp_reflector: bool,
    pub min_layer: i32,
    pub max_layer: i32,
    pub library_versions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CallConnectionDto {
    pub id: i64,
    pub ip: String,
    pub ipv6: String,
    pub port: i32,
    pub tcp: bool,
    pub turn: bool,
    pub stun: bool,
    pub peer_tag: Vec<u8>,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PhoneCallDto {
    /// `empty` | `waiting` | `requested` | `accepted` | `active` | `discarded`.
    pub state: String,
    pub id: i64,
    pub access_hash: i64,
    pub video: bool,
    /// Only the active `phoneCall` constructor carries this flag.
    pub conference_supported: bool,
    pub date: i32,
    pub admin_id: i64,
    pub participant_id: i64,
    pub g_a_hash: Vec<u8>,
    pub g_b: Vec<u8>,
    pub g_a_or_b: Vec<u8>,
    pub key_fingerprint: i64,
    pub protocol: Option<CallProtocolDto>,
    pub connections: Vec<CallConnectionDto>,
    pub p2p_allowed: bool,
    pub start_date: i32,
    pub receive_date: Option<i32>,
    /// `missed` | `disconnect` | `hangup` | `busy` | `migrate_conference_call`, empty when absent.
    pub discard_reason: String,
    pub duration: Option<i32>,
    pub need_rating: bool,
    pub need_debug: bool,
    pub custom_parameters_json: Option<String>,
}

fn protocol_dto(value: &PhoneCallProtocol) -> CallProtocolDto {
    let PhoneCallProtocol::PhoneCallProtocol(body) = value;
    CallProtocolDto {
        udp_p2p: body.udp_p2p.is_some(),
        udp_reflector: body.udp_reflector.is_some(),
        min_layer: body.min_layer,
        max_layer: body.max_layer,
        library_versions: vector_items(&body.library_versions).to_vec(),
    }
}

fn connection_dto(value: &PhoneConnection) -> CallConnectionDto {
    match value {
        PhoneConnection::PhoneConnection(body) => CallConnectionDto {
            id: body.id,
            ip: body.ip.clone(),
            ipv6: body.ipv6.clone(),
            port: body.port,
            tcp: body.tcp.is_some(),
            turn: false,
            stun: false,
            peer_tag: body.peer_tag.clone(),
            username: String::new(),
            password: String::new(),
        },
        PhoneConnection::PhoneConnectionWebrtc(body) => CallConnectionDto {
            id: body.id,
            ip: body.ip.clone(),
            ipv6: body.ipv6.clone(),
            port: body.port,
            tcp: false,
            turn: body.turn.is_some(),
            stun: body.stun.is_some(),
            peer_tag: Vec::new(),
            username: body.username.clone(),
            password: body.password.clone(),
        },
    }
}

fn discard_reason_name(reason: &PhoneCallDiscardReason) -> &'static str {
    match reason {
        PhoneCallDiscardReason::PhoneCallDiscardReasonMissed(_) => "missed",
        PhoneCallDiscardReason::PhoneCallDiscardReasonDisconnect(_) => "disconnect",
        PhoneCallDiscardReason::PhoneCallDiscardReasonHangup(_) => "hangup",
        PhoneCallDiscardReason::PhoneCallDiscardReasonBusy(_) => "busy",
        PhoneCallDiscardReason::PhoneCallDiscardReasonMigrateConferenceCall(_) => {
            "migrate_conference_call"
        }
    }
}

fn empty_dto(state: &str, id: i64) -> PhoneCallDto {
    PhoneCallDto {
        state: state.to_owned(),
        id,
        access_hash: 0,
        video: false,
        conference_supported: false,
        date: 0,
        admin_id: 0,
        participant_id: 0,
        g_a_hash: Vec::new(),
        g_b: Vec::new(),
        g_a_or_b: Vec::new(),
        key_fingerprint: 0,
        protocol: None,
        connections: Vec::new(),
        p2p_allowed: false,
        start_date: 0,
        receive_date: None,
        discard_reason: String::new(),
        duration: None,
        need_rating: false,
        need_debug: false,
        custom_parameters_json: None,
    }
}

pub fn phone_call_dto(value: &PhoneCall) -> PhoneCallDto {
    match value {
        PhoneCall::PhoneCallEmpty(body) => empty_dto("empty", body.id),
        PhoneCall::PhoneCallWaiting(body) => PhoneCallDto {
            video: body.video.is_some(),
            access_hash: body.access_hash,
            date: body.date,
            admin_id: body.admin_id,
            participant_id: body.participant_id,
            protocol: Some(protocol_dto(&body.protocol)),
            receive_date: body.receive_date,
            ..empty_dto("waiting", body.id)
        },
        PhoneCall::PhoneCallRequested(body) => PhoneCallDto {
            video: body.video.is_some(),
            access_hash: body.access_hash,
            date: body.date,
            admin_id: body.admin_id,
            participant_id: body.participant_id,
            g_a_hash: body.g_a_hash.clone(),
            protocol: Some(protocol_dto(&body.protocol)),
            ..empty_dto("requested", body.id)
        },
        PhoneCall::PhoneCallAccepted(body) => PhoneCallDto {
            video: body.video.is_some(),
            access_hash: body.access_hash,
            date: body.date,
            admin_id: body.admin_id,
            participant_id: body.participant_id,
            g_b: body.g_b.clone(),
            protocol: Some(protocol_dto(&body.protocol)),
            ..empty_dto("accepted", body.id)
        },
        PhoneCall::PhoneCall(body) => PhoneCallDto {
            video: body.video.is_some(),
            conference_supported: body.conference_supported.is_some(),
            access_hash: body.access_hash,
            date: body.date,
            admin_id: body.admin_id,
            participant_id: body.participant_id,
            g_a_or_b: body.g_a_or_b.clone(),
            key_fingerprint: body.key_fingerprint,
            protocol: Some(protocol_dto(&body.protocol)),
            connections: vector_boxed_items(&body.connections)
                .map(connection_dto)
                .collect(),
            p2p_allowed: body.p2p_allowed.is_some(),
            start_date: body.start_date,
            custom_parameters_json: body.custom_parameters.as_ref().map(|json| {
                let DataJson::DataJson(json) = json.as_ref();
                json.data.clone()
            }),
            ..empty_dto("active", body.id)
        },
        PhoneCall::PhoneCallDiscarded(body) => PhoneCallDto {
            video: body.video.is_some(),
            discard_reason: body
                .reason
                .as_ref()
                .map(|reason| discard_reason_name(reason).to_owned())
                .unwrap_or_default(),
            duration: body.duration,
            need_rating: body.need_rating.is_some(),
            need_debug: body.need_debug.is_some(),
            ..empty_dto("discarded", body.id)
        },
    }
}

#[cfg(test)]
#[path = "../tests/unit/calls_tests.rs"]
mod tests;
