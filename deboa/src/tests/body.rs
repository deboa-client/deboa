use crate::{TestResult, response::IntoBody};
use bytes::Bytes;
use hyper_body_utils::HttpBody;

#[test]
fn test_str_into_body() -> TestResult<()> {
    let text_body: HttpBody = "text".into_body();
    match text_body {
        HttpBody::Standard(e) => {
            assert_eq!(e.into_inner(), Some(Bytes::from_static(b"text")));
        }
        _ => panic!("Expected Standard body"),
    }
    Ok(())
}

#[test]
fn test_vec_into_body() -> TestResult<()> {
    let text_body: HttpBody = Vec::from(b"text").into_body();
    match text_body {
        HttpBody::Standard(e) => {
            assert_eq!(e.into_inner(), Some(Bytes::from_static(b"text")));
        }
        _ => panic!("Expected Standard body"),
    }
    Ok(())
}
