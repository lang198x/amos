use lang198x_amos::{CheckStatus, Profile, check};

#[test]
fn retained_native_inputs_have_independent_host_expectations() {
    let profile = Profile {
        id: "amos-pro-2.00-observed",
        extensions: &[],
    };
    for source in [
        include_str!("../corpus/probes/boundaries.amos.txt"),
        include_str!("../corpus/probes/comments.amos.txt"),
        include_str!("../corpus/probes/unsupported-print.amos.txt"),
    ] {
        assert_eq!(
            check(source, &profile).map(|checked| checked.status),
            Ok(CheckStatus::SupportedStructure)
        );
    }
    // AMOS Professional refused both of these.
    for source in [
        include_str!("../corpus/probes/end-argument.amos.txt"),
        include_str!("../corpus/probes/wait-argument.amos.txt"),
    ] {
        assert_eq!(
            check(source, &profile).map(|checked| checked.status),
            Ok(CheckStatus::Invalid)
        );
    }
}
