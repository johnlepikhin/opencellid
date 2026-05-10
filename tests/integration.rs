//! End-to-end tests against a `wiremock` server.

#![cfg(feature = "async")]

use opencellid::{
    ApiErrorCode, AreaQuery, Bbox, CellKey, Client, ClientBuilder, Error, GetCellsInAreaParams,
    Measurement, Radio,
};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> Client {
    ClientBuilder::new()
        .api_key("test_key")
        .base_url(format!("{}/", server.uri()))
        .unwrap()
        .build()
        .unwrap()
}

#[tokio::test]
async fn get_cell_returns_parsed_record() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cell/get"))
        .and(query_param("key", "test_key"))
        .and(query_param("mcc", "250"))
        .and(query_param("cellid", "42"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"lat":55.7,"lon":37.6,"mcc":250,"mnc":1,"lac":7,"cellid":42,"range":1000,"samples":12,"changeable":1,"averageSignalStrength":-95,"radio":"LTE"}"#,
        ))
        .mount(&server)
        .await;

    let cell = client(&server)
        .get_cell(CellKey::new(250, 1, 7, 42).with_radio(Radio::Lte))
        .await
        .expect("call ok");
    assert_eq!(cell.cell_id, 42);
    assert_eq!(cell.radio, Some(Radio::Lte));
    assert_eq!(cell.avg_signal, -95);
    assert!(cell.changeable);
}

#[tokio::test]
async fn get_cell_maps_api_error() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cell/get"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(r#"{"err":2,"msg":"invalid api key"}"#),
        )
        .mount(&server)
        .await;

    let err = client(&server)
        .get_cell(CellKey::new(250, 1, 7, 42))
        .await
        .unwrap_err();
    match err {
        Error::Api { code, message } => {
            assert_eq!(code, ApiErrorCode::InvalidApiKey);
            assert_eq!(message, "invalid api key");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn get_cell_maps_http_429() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cell/get"))
        .respond_with(ResponseTemplate::new(429).set_body_string("daily limit"))
        .mount(&server)
        .await;

    let err = client(&server)
        .get_cell(CellKey::new(250, 1, 7, 42))
        .await
        .unwrap_err();
    match err {
        Error::Api { code, .. } => assert_eq!(code, ApiErrorCode::DailyLimitExceeded),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn get_cell_truncates_large_error_body() {
    let server = MockServer::start().await;
    let big = "x".repeat(2000);
    Mock::given(method("GET"))
        .and(path("/cell/get"))
        .respond_with(ResponseTemplate::new(500).set_body_string(big))
        .mount(&server)
        .await;

    let err = client(&server)
        .get_cell(CellKey::new(250, 1, 7, 42))
        .await
        .unwrap_err();
    match err {
        Error::Api { message, .. } => {
            assert!(message.len() < 1024);
            assert!(message.contains("(2000 bytes total)"));
        }
        _ => panic!(),
    }
}

#[tokio::test]
async fn get_cells_in_area_size_returns_count() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cell/getInAreaSize"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"count":17}"#))
        .mount(&server)
        .await;

    let bbox = Bbox::new(55.0, 37.0, 56.0, 38.0).unwrap();
    let count = client(&server)
        .get_cells_in_area_size(AreaQuery::new(bbox).mcc(250))
        .await
        .unwrap();
    assert_eq!(count.count, 17);
}

#[cfg(feature = "csv")]
#[tokio::test]
async fn get_cells_in_area_parses_csv() {
    let server = MockServer::start().await;

    let csv = "lat,lon,mcc,mnc,lac,cellid,averageSignalStrength,range,samples,changeable,radio\n\
               55.7,37.6,250,1,7,42,-95,1000,12,1,LTE\n\
               55.8,37.7,250,2,8,43,-100,500,5,0,GSM\n";
    Mock::given(method("GET"))
        .and(path("/cell/getInArea"))
        .respond_with(ResponseTemplate::new(200).set_body_string(csv))
        .mount(&server)
        .await;

    let bbox = Bbox::new(55.0, 37.0, 56.0, 38.0).unwrap();
    let params = GetCellsInAreaParams::new(AreaQuery::new(bbox)).limit(10);
    let cells = client(&server).get_cells_in_area(params).await.unwrap();
    assert_eq!(cells.len(), 2);
    assert_eq!(cells[0].radio, Some(Radio::Lte));
    assert_eq!(cells[1].cell_id, 43);
}

#[tokio::test]
async fn add_measurement_sends_expected_query() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/measure/add"))
        .and(query_param("key", "test_key"))
        .and(query_param("act", "LTE"))
        .and(query_param("mcc", "250"))
        .and(query_param("cellid", "42"))
        .and(query_param("signal", "-95"))
        .and(query_param("rating", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_string("0,OK"))
        .mount(&server)
        .await;

    let m = Measurement::new(55.7558, 37.6173, 250, 1, 7, 42, Radio::Lte)
        .unwrap()
        .with_signal(-95)
        .with_rating(50);

    client(&server).add_measurement(&m).await.expect("submit ok");
}

#[tokio::test]
async fn upload_csv_oversized_fails_before_request() {
    use opencellid::Error;
    let server = MockServer::start().await;
    // Wiremock without expectations — if the client attempts a request, the test
    // still passes (mounting succeeds), but the assertion guards against that
    // by inspecting the error type.
    let big = vec![0u8; 2 * 1024 * 1024 + 1];
    let err = client(&server).upload_csv(big).await.unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)), "got {err:?}");
}

#[tokio::test]
async fn upload_response_strict_ok_check() {
    let server = MockServer::start().await;
    // "NOTOK" is not a success — the previous loose `contains("OK")` would have
    // accepted it. The strict matcher must reject.
    Mock::given(method("POST"))
        .and(path("/measure/uploadCsv"))
        .respond_with(ResponseTemplate::new(200).set_body_string("NOTOK"))
        .mount(&server)
        .await;

    let err = client(&server)
        .upload_csv(b"mcc,mnc,lac,cellid,lon,lat\n250,1,7,42,37.6,55.7\n".to_vec())
        .await
        .unwrap_err();
    match err {
        Error::Parse(_) => {}
        other => panic!("expected Parse error, got {other:?}"),
    }
}

#[cfg(feature = "blocking")]
#[test]
fn blocking_get_cell_round_trip() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let server = rt.block_on(MockServer::start());

    rt.block_on(
        Mock::given(method("GET"))
            .and(path("/cell/get"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"lat":1.0,"lon":2.0,"mcc":250,"mnc":1,"lac":7,"cellid":42,"range":0,"samples":0,"changeable":0,"averageSignalStrength":0}"#,
            ))
            .mount(&server),
    );

    let client = ClientBuilder::new()
        .api_key("k")
        .base_url(format!("{}/", server.uri()))
        .unwrap()
        .build_blocking()
        .unwrap();
    let cell = client.get_cell(CellKey::new(250, 1, 7, 42)).unwrap();
    assert_eq!(cell.cell_id, 42);
}
