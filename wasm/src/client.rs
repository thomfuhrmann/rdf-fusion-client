use std::sync::Arc;

use datafusion::logical_expr::async_udf::AsyncScalarUDF;
use geordf_fusion::scalar_udf::A5GeoZarrUdf;
use rdf_fusion_wasm::context::{
    JsEngineConfig, JsExplainConfig, JsQuadStorageEncoding, create_http_parquet_context,
};
use rdf_fusion_wasm::store::JsStore;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::js_sys;

#[wasm_bindgen]
pub async fn create_rdf_fusion_client(url: &str) -> Result<JsStore, JsValue> {
    let metrics = JsExplainConfig::new(false, false);
    let custom_config = js_sys::Object::new();
    let settings = JsEngineConfig::new(512, metrics, custom_config, 32);
    let encoding = JsQuadStorageEncoding::String;
    let context = create_http_parquet_context(url, encoding, settings).await?;
    let encodings = context.inner().encodings();
    let udf = A5GeoZarrUdf::new(encodings.clone());
    let _ = context.inner().functions().register_udf(Arc::new(
        AsyncScalarUDF::new(Arc::new(udf)).into_scalar_udf(),
    ));
    let store = JsStore::new(context);
    Ok(store)
}

#[cfg(test)]
mod tests {
    wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

    use a5_geozarr::query::QueryCoordsBuilder;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::*;

    use crate::client::create_rdf_fusion_client;

    #[wasm_bindgen_test]
    async fn test_create_client() -> Result<(), JsValue> {
        let client = create_rdf_fusion_client(
            "https://webgis.geoinformation.dev/rdf-fusion/digital_twin/parquet/",
        )
        .await?;

        let query_coords = QueryCoordsBuilder::new()
            .insert_range_dt_str(
                "time",
                Some("2025-09-01T00:00:00Z"),
                Some("2025-12-01T00:00:00Z"),
            )
            .unwrap()
            .build();

        let json_coords = serde_json::to_string(&query_coords).unwrap();
        console_log!("{json_coords:?}");

        let query = format!(
            r#"
    PREFIX a5: <https://a5geo.org/>
    PREFIX hzb: <https://resource.geosphere.at/hzb/>

    SELECT ?cell (<https://geosphere.at/fetchGeoZarr>(?cell, '{json_coords}', 'RR') AS ?cellValue)
    WHERE {{
        hzb:2-370-87-25-0-0-0-0-0 a5:hasCell ?cell .
    }}
    "#
        );

        let result = client.query(&query, 10).await?;
        // let result = client
        //     .query("SELECT ?s ?p ?o WHERE { ?s ?p ?o }", 10)
        //     .await?;
        console_log!("Result: {result:?}");
        Ok(())
    }
}
