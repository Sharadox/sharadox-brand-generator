//! A tiny SVG/XML tree, written either as an Inkscape source file
//! (`inkscape.svg`) or as a production file (`index.svg`).

/// One XML element. Attributes keep the order they were added in.
#[derive(Clone, Debug)]
pub struct Node {
	pub name: String,
	pub attributes: Vec<(String, String)>,
	pub children: Vec<Node>,
	pub text: Option<String>,
}

impl Node {
	pub fn new(name: &str) -> Self {
		Node {
			name: name.to_string(),
			attributes: Vec::new(),
			children: Vec::new(),
			text: None,
		}
	}

	pub fn attribute(mut self, key: &str, value: impl Into<String>) -> Self {
		self.attributes.push((key.to_string(), value.into()));
		self
	}

	pub fn child(mut self, child: Node) -> Self {
		self.children.push(child);
		self
	}

	pub fn children(
		mut self,
		children: impl IntoIterator<Item = Node>,
	) -> Self {
		self.children.extend(children);
		self
	}

	pub fn text(mut self, text: impl Into<String>) -> Self {
		self.text = Some(text.into());
		self
	}

	pub fn text_option(mut self, text: Option<String>) -> Self {
		self.text = text;
		self
	}

	/// An attribute's value.
	pub fn get(&self, key: &str) -> Option<&str> {
		self.attributes
			.iter()
			.find(|(name, _)| name == key)
			.map(|(_, value)| value.as_str())
	}

	/// Changes an attribute's value, in place (it must exist).
	pub fn set(&mut self, key: &str, value: String) {
		let attribute = self
			.attributes
			.iter_mut()
			.find(|(name, _)| name == key)
			.expect("no such attribute");
		attribute.1 = value;
	}

	/// Calls `change` on every attribute value of this node and its children.
	pub fn map_values(&mut self, change: &impl Fn(&str) -> String) {
		for (_, value) in self.attributes.iter_mut() {
			*value = change(value);
		}
		for child in self.children.iter_mut() {
			child.map_values(change);
		}
	}
}

/// Joins style properties in the given order: `key: value; key: value`.
pub fn style<K: AsRef<str>>(properties: &[(K, String)]) -> String {
	properties
		.iter()
		.map(|(key, value)| format!("{}: {value}", key.as_ref()))
		.collect::<Vec<_>>()
		.join("; ")
}

/// Splits a style attribute back into its properties.
pub fn parse_style(value: &str) -> Vec<(String, String)> {
	value
		.split(';')
		.filter_map(|property| {
			let (key, value) = property.split_once(':')?;
			Some((key.trim().to_string(), value.trim().to_string()))
		})
		.collect()
}

/// Writes a number with full precision but without float noise:
/// `16.875`, `270`, `1.6875`.
pub fn number(value: f64) -> String {
	let text = format!("{value:.12}");
	let text = text.trim_end_matches('0').trim_end_matches('.');
	if text == "-0" {
		"0".to_string()
	} else {
		text.to_string()
	}
}

fn escape(value: &str) -> String {
	value
		.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
}

/// Serializes a node. Prettier formats the result afterwards.
pub fn serialize(node: &Node) -> String {
	let mut output = String::new();
	write(node, 0, &mut output);
	output
}

fn write(node: &Node, depth: usize, output: &mut String) {
	let indent = "\t".repeat(depth);
	output.push_str(&indent);
	output.push('<');
	output.push_str(&node.name);
	for (key, value) in &node.attributes {
		output.push_str(&format!(" {key}=\"{}\"", escape(value)));
	}
	if let Some(text) = &node.text {
		output.push_str(&format!(">{}</{}>\n", text, node.name));
	} else if node.children.is_empty() {
		// Groups stay open/close pairs (`></g>`); shapes self-close.
		if node.name == "g" || node.name == "svg" {
			output.push_str(&format!("></{}>\n", node.name));
		} else {
			output.push_str(" />\n");
		}
	} else {
		output.push_str(">\n");
		for child in &node.children {
			write(child, depth + 1, output);
		}
		output.push_str(&indent);
		output.push_str(&format!("</{}>\n", node.name));
	}
}
