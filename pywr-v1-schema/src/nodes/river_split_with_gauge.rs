use crate::nodes::NodeMeta;
use crate::parameters::{
    OptionalParameterValues, ParameterValue, ParameterValueType, ParameterValueTypeMut,
};
use pywr_v1_schema_macros::PywrNode;
use std::collections::HashMap;

#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema, Debug, Clone, PywrNode)]
pub struct RiverSplitWithGaugeNode {
    #[serde(flatten)]
    pub meta: NodeMeta,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mrf: Option<ParameterValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mrf_cost: Option<ParameterValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<ParameterValue>,
    pub factors: OptionalParameterValues,
    pub slot_names: Vec<String>,
}

impl RiverSplitWithGaugeNode {
    pub fn node_references(&self) -> HashMap<&str, Vec<&str>> {
        HashMap::new()
    }
}

#[cfg(test)]
mod tests {
    use super::RiverSplitWithGaugeNode;
    use crate::parameters::ParameterValueType;

    #[test]
    fn test_river_split_with_gauge_null_factor() {
        let data = r#"
            {
              "type": "RiverSplitWithGauge",
              "name": "Gauge",
              "mrf": 40.0,
              "mrf_cost": -1000,
              "factors": [null, 1],
              "slot_names": ["river", "abstraction"]
            }
            "#;

        let node: RiverSplitWithGaugeNode = serde_json::from_str(data).unwrap();

        assert!(node.factors[0].is_none());
        assert!(node.factors[1].is_some());
        assert!(matches!(
            node.parameters().get("factors"),
            Some(ParameterValueType::OptionalList(_))
        ));
    }
}
