use crate::nodes::NodeMeta;
use crate::parameters::{
    OptionalParameterValues, ParameterValueType, ParameterValueTypeMut, ParameterValues,
};
use pywr_v1_schema_macros::PywrNode;
use std::collections::HashMap;

#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema, Debug, Clone, PywrNode)]
pub struct RiverSplitNode {
    #[serde(flatten)]
    pub meta: NodeMeta,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_flows: Option<OptionalParameterValues>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub costs: Option<ParameterValues>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot_names: Option<Vec<String>>,
    pub factors: OptionalParameterValues,
}

impl RiverSplitNode {
    pub fn node_references(&self) -> HashMap<&str, Vec<&str>> {
        HashMap::new()
    }
}

#[cfg(test)]
mod tests {
    use super::RiverSplitNode;
    use crate::parameters::ParameterValueType;

    #[test]
    fn test_river_split_null_factor() {
        let data = r#"
            {
              "type": "riversplit",
              "name": "split",
              "max_flows": [null, 10.0],
              "factors": [null, 1.0],
              "slot_names": ["river", "abstraction"]
            }
            "#;

        let node: RiverSplitNode = serde_json::from_str(data).unwrap();

        assert!(node.factors[0].is_none());
        assert!(node.factors[1].is_some());

        let params = node.parameters();
        assert!(matches!(
            params.get("factors"),
            Some(ParameterValueType::OptionalList(_))
        ));
        assert!(matches!(
            params.get("max_flows"),
            Some(ParameterValueType::OptionalList(_))
        ));
    }
}
