use super::*;
use mono_proto::latest::api::{
    PhoneCallConstructor, PhoneCallProtocolConstructor, PhoneCallRequestedConstructor, True,
    TrueConstructor, Vector, VectorConstructor,
};

fn protocol() -> Box<PhoneCallProtocol> {
    Box::new(PhoneCallProtocol::PhoneCallProtocol(
        PhoneCallProtocolConstructor {
            flags: 0,
            udp_p2p: None,
            udp_reflector: None,
            min_layer: 65,
            max_layer: 92,
            library_versions: Box::new(Vector::Vector(VectorConstructor {
                field_0: 1,
                field_1: vec!["3.0.0".into()],
            })),
        },
    ))
}

#[test]
fn active_call_maps_conference_supported_flag() {
    let call = PhoneCall::PhoneCall(PhoneCallConstructor {
        flags: (1 << 6) | (1 << 8),
        p2p_allowed: None,
        video: Some(Box::new(True::True(TrueConstructor {}))),
        conference_supported: Some(Box::new(True::True(TrueConstructor {}))),
        id: 7,
        access_hash: 8,
        date: 9,
        admin_id: 10,
        participant_id: 11,
        g_a_or_b: vec![1; 256],
        key_fingerprint: -12,
        protocol: protocol(),
        connections: Box::new(Vector::Vector(VectorConstructor {
            field_0: 0,
            field_1: Vec::new(),
        })),
        start_date: 13,
        custom_parameters: None,
    });
    let dto = phone_call_dto(&call);
    assert_eq!(dto.state, "active");
    assert!(dto.video);
    assert!(dto.conference_supported);
    assert_eq!(dto.key_fingerprint, -12);
    assert_eq!(dto.g_a_or_b.len(), 256);
}

#[test]
fn requested_call_has_no_conference_supported() {
    let call = PhoneCall::PhoneCallRequested(PhoneCallRequestedConstructor {
        flags: 0,
        video: None,
        id: 7,
        access_hash: 8,
        date: 9,
        admin_id: 10,
        participant_id: 11,
        g_a_hash: vec![2; 32],
        protocol: protocol(),
    });
    let dto = phone_call_dto(&call);
    assert_eq!(dto.state, "requested");
    assert!(!dto.conference_supported);
    assert_eq!(dto.g_a_hash, vec![2; 32]);
}
