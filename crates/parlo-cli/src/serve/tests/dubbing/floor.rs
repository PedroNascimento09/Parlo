use super::*;

#[test]
fn a_floor_outside_the_range_is_refused_by_the_dubbing_route() {
    let refused = dub_root_route(&[("x-parlo-duck-floor", "1.5")], b"");
    assert!(refused.starts_with("HTTP/1.1 400 Bad Request"), "{refused}");
    assert!(
        body_of(&refused).contains("between 0 and 1"),
        "the route says why the floor is refused: {refused}"
    );
    let nonsense = dub_root_route(&[("x-parlo-duck-floor", "half")], b"");
    assert!(
        nonsense.starts_with("HTTP/1.1 400 Bad Request"),
        "{nonsense}"
    );
    assert!(body_of(&nonsense).contains("not a number"), "{nonsense}");
    // A floor inside the range is not what stops the request; the missing file
    // is, so the value itself was accepted.
    let accepted = dub_root_route(&[("x-parlo-duck-floor", "0.2")], b"");
    assert!(
        !body_of(&accepted).contains("duck floor"),
        "0.2 is a floor a render accepts: {accepted}"
    );
}
