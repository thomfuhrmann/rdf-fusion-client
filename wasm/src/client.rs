use rdf_fusion_wasm::context::{
    JsEngineConfig, JsQuadStorageEncoding, create_http_parquet_context,
};
use rdf_fusion_wasm::store::JsStore;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub async fn create_rdf_fusion_client(
    url: &str,
    encoding: JsQuadStorageEncoding,
    settings: JsEngineConfig,
) -> Result<(), JsValue> {
    let context = create_http_parquet_context(url, encoding, settings).await?;
    let _store = JsStore::new(context);
    Ok(())
}
