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
    let _udf = A5GeoZarrUdf::new(encodings.clone());
    let store = JsStore::new(context);
    Ok(store)
}

#[cfg(test)]
mod tests {
    use geordf_fusion::scalar_udf::A5GeoZarrUdf;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::wasm_bindgen_test;

    use crate::client::create_rdf_fusion_client;

    #[wasm_bindgen_test]
    async fn test_create_client() -> Result<(), JsValue> {
        let client = create_rdf_fusion_client(
            "https://webgis.geoinformation.dev/rdf-fusion/digital_twin/parquet/",
        )
        .await?;
        let result = client
            .query("SELECT ?s ?p ?o WHERE { ?s ?p ?o }", 10)
            .await?;
        println!("{result:?}");
        Ok(())
    }
}
