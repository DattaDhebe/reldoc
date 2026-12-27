//! Minimal read-only wire schema for AAPT2's Resources.proto. Skip everything
//! except the XML tree and primitive/string attributes used by the manifest.
use super::manifest::{Attributes, Manifest};
use anyhow::{Context, Result, ensure};
use prost::Message;

#[derive(Message)]
struct Node {
    #[prost(message, optional, tag = "1")]
    element: Option<Element>,
    #[prost(string, optional, tag = "2")]
    text: Option<String>,
}

#[derive(Message)]
struct Element {
    #[prost(string, tag = "2")]
    namespace: String,
    #[prost(string, tag = "3")]
    name: String,
    // Keep nested messages length-delimited until the reader checks
    // fanout and depth. This also avoids eagerly allocating a whole tree.
    #[prost(bytes = "vec", repeated, tag = "4")]
    attributes: Vec<Vec<u8>>,
    #[prost(bytes = "vec", repeated, tag = "5")]
    children: Vec<Vec<u8>>,
}

#[derive(Message)]
struct Attribute {
    #[prost(string, tag = "1")]
    namespace: String,
    #[prost(string, tag = "2")]
    name: String,
    #[prost(string, tag = "3")]
    raw: String,
    #[prost(message, optional, tag = "6")]
    item: Option<Item>,
}

#[derive(Message)]
struct Item {
    #[prost(message, optional, tag = "2")]
    string: Option<Text>,
    #[prost(message, optional, tag = "3")]
    raw: Option<Text>,
    #[prost(message, optional, tag = "7")]
    primitive: Option<Primitive>,
}

#[derive(Message)]
struct Text {
    #[prost(string, tag = "1")]
    value: String,
}

#[derive(Message)]
struct Primitive {
    #[prost(int32, optional, tag = "6")]
    decimal: Option<i32>,
    #[prost(uint32, optional, tag = "7")]
    hex: Option<u32>,
    #[prost(bool, optional, tag = "8")]
    boolean: Option<bool>,
}

impl Item {
    fn value(self) -> Option<String> {
        let prim = self.primitive.unwrap_or_default();
        self.string
            .or(self.raw)
            .map(|s| s.value)
            .or_else(|| prim.decimal.map(|n| n.to_string()))
            .or_else(|| prim.hex.map(|n| n.to_string()))
            .or_else(|| prim.boolean.map(|b| b.to_string()))
    }
}

fn visit(buf: &[u8], manifest: &mut Manifest, depth: usize) -> Result<()> {
    ensure!(depth < 64, "manifest tree too deep");
    let node = Node::decode(buf).context("invalid AAB protobuf manifest")?;
    let Some(element) = node.element else {
        ensure!(
            depth != 0 && node.text.is_some(),
            "missing XML element in bundle manifest"
        );
        return Ok(());
    };
    ensure!(
        node.text.is_none() && element.attributes.len() <= 512 && element.children.len() <= 32_768,
        "invalid or oversized manifest node"
    );
    let mut attrs = Attributes::default();
    for data in element.attributes {
        let attribute = Attribute::decode(data.as_slice()).context("invalid protobuf attribute")?;
        let value = attribute
            .item
            .and_then(Item::value)
            .unwrap_or(attribute.raw);
        attrs.add(&attribute.namespace, &attribute.name, &value)?;
    }
    manifest.element(depth, &element.namespace, &element.name, attrs)?;
    for child in element.children {
        visit(&child, manifest, depth + 1)?;
    }
    Ok(())
}

pub(super) fn parse(buf: &[u8]) -> Result<Manifest> {
    let mut manifest = Manifest::default();
    visit(buf, &mut manifest, 0)?;
    Ok(manifest)
}

#[cfg(test)]
pub(super) fn example(split: &str, delivery: &str) -> Vec<u8> {
    use super::manifest::ANDROID;
    fn attr(name: &str, value: &str) -> Vec<u8> {
        Attribute {
            name: name.into(),
            raw: value.into(),
            ..Default::default()
        }
        .encode_to_vec()
    }
    fn element(ns: &str, name: &str, attributes: Vec<Vec<u8>>, children: Vec<Vec<u8>>) -> Vec<u8> {
        let node = Element {
            namespace: ns.into(),
            name: name.into(),
            attributes,
            children,
        };
        Node {
            element: Some(node),
            text: None,
        }
        .encode_to_vec()
    }
    let number = Attribute {
        namespace: ANDROID.into(),
        name: "minSdkVersion".into(),
        raw: String::new(),
        item: Some(Item {
            primitive: Some(Primitive {
                decimal: Some(24),
                ..Default::default()
            }),
            ..Default::default()
        }),
    };
    let mut attrs = vec![
        attr("package", "org.example.app"),
        attr("versionCode", "12"),
        attr("versionName", "نسخة ٢"),
    ];
    let mut children = vec![element(
        "",
        "uses-sdk",
        vec![number.encode_to_vec(), attr("targetSdkVersion", "35")],
        vec![],
    )];
    if !split.is_empty() {
        attrs.push(attr("split", split));
        let ns = "http://schemas.android.com/apk/distribution";
        if delivery == "legacy-on-demand" {
            children.push(element(
                ns,
                "module",
                vec![attr("onDemand", "true")],
                vec![],
            ));
        } else {
            let mode = if delivery == "conditions" {
                let conditions = element(ns, "conditions", vec![], vec![]);
                element(ns, "install-time", vec![], vec![conditions])
            } else {
                element(ns, delivery, vec![], vec![])
            };
            let declaration = element(ns, "delivery", vec![], vec![mode]);
            children.push(element(ns, "module", vec![], vec![declaration]));
        }
    }
    element("", "manifest", attrs, children)
}
