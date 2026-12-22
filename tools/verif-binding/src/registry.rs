//! Lecture de `vk.xml`, le registre à partir duquel Khronos génère `vulkan_core.h`.
//!
//! On n'en garde que ce qui a un effet sur le binding : la forme des types, la valeur des
//! constantes et la signature des fonctions.

use roxmltree::{Document, Node};
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Un type tel qu'il apparaît dans une déclaration C.
#[derive(Debug, Clone, PartialEq)]
pub enum CType {
    Base(String),
    Ptr { is_const: bool, to: Box<CType> },
    Array(Box<CType>, u64),
}

impl fmt::Display for CType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CType::Base(name) => write!(f, "{name}"),
            CType::Ptr { is_const, to } => match (is_const, &**to) {
                (true, CType::Ptr { .. }) => write!(f, "{to} const*"),
                (true, _) => write!(f, "const {to}*"),
                (false, _) => write!(f, "{to}*"),
            },
            CType::Array(element, len) => write!(f, "{element}[{len}]"),
        }
    }
}

/// Champ de structure ou paramètre de fonction.
#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub ty: CType,
    /// Valeur imposée, présente seulement sur les champs `sType`.
    pub fixed_value: Option<String>,
    /// Champ de bits C (`uint32_t mask : 8`), sans équivalent direct en Rust.
    pub bitfield: bool,
}

#[derive(Debug, Clone)]
pub struct Signature {
    pub ret: CType,
    pub params: Vec<Member>,
}

#[derive(Debug, Clone)]
pub enum Kind {
    /// Structure ou union.
    Aggregate {
        is_union: bool,
        members: Vec<Member>,
    },
    Handle {
        dispatchable: bool,
    },
    /// Énumération ou drapeaux ; largeur en bits.
    Enum {
        bits: u32,
    },
    /// `VkBool32`, `VkDeviceSize`... : simple renommage d'un type C.
    Typedef(String),
    FnPointer(Signature),
}

#[derive(Debug, Clone)]
pub struct Constant {
    pub value: i128,
    /// Énumération à laquelle la constante appartient (nom canonique).
    pub owner: Option<String>,
}

#[derive(Default)]
pub struct Registry {
    pub header_version: String,
    pub kinds: HashMap<String, Kind>,
    pub constants: HashMap<String, Constant>,
    pub commands: HashMap<String, Signature>,
    pub extensions: HashSet<String>,
    type_aliases: HashMap<String, String>,
}

impl Registry {
    pub fn parse(xml: &str) -> Result<Registry, String> {
        let options = roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() };
        let doc = Document::parse_with_options(xml, options).map_err(|e| e.to_string())?;
        let root = doc.root_element();
        let mut registry = Registry::default();

        // Les constantes d'abord : elles servent de taille de tableau dans les structures.
        registry.read_enums(root);
        registry.read_types(root);
        registry.read_commands(root);
        registry.link_owners();
        Ok(registry)
    }

    /// Nom unique d'un type : suit les alias (`...KHR` promu dans le cœur) et confond
    /// `VkXxxFlagBits` avec `VkXxxFlags`, qui ont la même représentation.
    pub fn canonical(&self, name: &str) -> String {
        let resolved = self.follow_alias(name);
        self.follow_alias(&resolved.replace("FlagBits", "Flags"))
    }

    pub fn kind(&self, name: &str) -> Option<&Kind> {
        self.kinds.get(&self.canonical(name))
    }

    fn follow_alias(&self, name: &str) -> String {
        let mut current = name;
        while let Some(next) = self.type_aliases.get(current) {
            current = next;
        }
        current.to_string()
    }

    fn read_enums(&mut self, root: Node) {
        let mut aliases: Vec<(String, String)> = Vec::new();

        for group in children(root, "enums") {
            let owner = match group.attribute("type") {
                Some("enum" | "bitmask") => group.attribute("name"),
                _ => None,
            };
            if let Some(name) = owner {
                let bits = group.attribute("bitwidth").and_then(|b| b.parse().ok()).unwrap_or(32);
                self.kinds.insert(name.replace("FlagBits", "Flags"), Kind::Enum { bits });
            }
            for item in children(group, "enum") {
                self.read_constant(item, owner, None, &mut aliases);
            }
        }

        for feature in children(root, "feature") {
            for item in children(feature, "require").flat_map(|r| children(r, "enum")) {
                self.read_constant(item, item.attribute("extends"), None, &mut aliases);
            }
            // VK_API_VERSION_1_x est une macro C : on recalcule sa valeur depuis « 1.x ».
            if let Some((major, minor)) = feature.attribute("number").and_then(|n| n.split_once('.'))
                && let (Ok(major), Ok(minor)) = (major.parse::<i128>(), minor.parse::<i128>())
            {
                let value = major << 22 | minor << 12;
                self.constants
                    .insert(format!("VK_API_VERSION_{major}_{minor}"), Constant { value, owner: None });
            }
        }

        for extension in children(root, "extensions").flat_map(|e| children(e, "extension")) {
            let supported = extension.attribute("supported").unwrap_or("");
            if !supported.split(',').any(|api| api == "vulkan") {
                continue;
            }
            self.extensions.extend(extension.attribute("name").map(String::from));
            let number = extension.attribute("number").and_then(|n| n.parse().ok());
            for item in children(extension, "require").flat_map(|r| children(r, "enum")) {
                self.read_constant(item, item.attribute("extends"), number, &mut aliases);
            }
        }

        // Un alias peut viser un autre alias déclaré plus loin : on répète tant qu'on avance.
        loop {
            let before = aliases.len();
            aliases.retain(|(name, target)| match self.constants.get(target).cloned() {
                Some(constant) => {
                    self.constants.entry(name.clone()).or_insert(constant);
                    false
                }
                None => true,
            });
            if aliases.len() == before {
                break;
            }
        }
    }

    fn read_constant(
        &mut self,
        item: Node,
        owner: Option<&str>,
        extension_number: Option<i128>,
        aliases: &mut Vec<(String, String)>,
    ) {
        let Some(name) = item.attribute("name") else { return };
        let integer = |attribute| item.attribute(attribute).and_then(|v: &str| v.parse::<i128>().ok());

        let value = if let Some(target) = item.attribute("alias") {
            aliases.push((name.to_string(), target.to_string()));
            None
        } else if let Some(position) = integer("bitpos") {
            Some(1 << position)
        } else if let Some(offset) = integer("offset") {
            // Règle de Khronos : chaque extension possède une plage de 1000 valeurs.
            integer("extnumber").or(extension_number).map(|number| {
                let value = 1_000_000_000 + (number - 1) * 1000 + offset;
                if item.attribute("dir") == Some("-") { -value } else { value }
            })
        } else {
            item.attribute("value").and_then(parse_c_integer)
        };

        if let Some(value) = value {
            let owner = owner.map(String::from);
            self.constants.entry(name.to_string()).or_insert(Constant { value, owner });
        }
    }

    fn read_types(&mut self, root: Node) {
        for node in children(root, "types").flat_map(|t| children(t, "type")) {
            let name = node
                .attribute("name")
                .or_else(|| child_text(node, "name"))
                .or_else(|| children(node, "proto").next().and_then(|p| child_text(p, "name")));
            let Some(name) = name.map(String::from) else { continue };

            if let Some(target) = node.attribute("alias") {
                self.type_aliases.insert(name, target.to_string());
                continue;
            }
            if name == "VK_HEADER_VERSION" {
                let last = node.children().filter_map(|n| n.text()).next_back().unwrap_or("");
                self.header_version = last.trim().to_string();
                continue;
            }
            let base = child_text(node, "type");
            let kind = match node.attribute("category") {
                Some(category @ ("struct" | "union")) => Kind::Aggregate {
                    is_union: category == "union",
                    members: children(node, "member").map(|m| self.read_member(m, false)).collect(),
                },
                Some("handle") => Kind::Handle { dispatchable: base == Some("VK_DEFINE_HANDLE") },
                Some("bitmask") => Kind::Enum { bits: if base == Some("VkFlags64") { 64 } else { 32 } },
                Some("enum") => match self.kinds.get(&name.replace("FlagBits", "Flags")) {
                    Some(_) => continue,
                    None => Kind::Enum { bits: 32 },
                },
                Some("basetype") => match base {
                    Some(base) => Kind::Typedef(base.to_string()),
                    None => continue,
                },
                Some("funcpointer") => match self.read_signature(node) {
                    Some(signature) => Kind::FnPointer(signature),
                    None => continue,
                },
                _ => continue,
            };
            self.kinds.insert(name, kind);
        }
    }

    fn read_commands(&mut self, root: Node) {
        let mut aliases = Vec::new();
        for node in children(root, "commands").flat_map(|c| children(c, "command")) {
            if let (Some(name), Some(target)) = (node.attribute("name"), node.attribute("alias")) {
                aliases.push((name.to_string(), target.to_string()));
            } else if let Some(name) = children(node, "proto").next().and_then(|p| child_text(p, "name"))
                && let Some(signature) = self.read_signature(node)
            {
                self.commands.insert(name.to_string(), signature);
            }
        }
        for (name, target) in aliases {
            if let Some(signature) = self.commands.get(&target).cloned() {
                self.commands.insert(name, signature);
            }
        }
    }

    fn read_signature(&self, node: Node) -> Option<Signature> {
        let ret = self.read_member(children(node, "proto").next()?, true).ty;
        let params = children(node, "param").map(|p| self.read_member(p, true)).collect();
        Some(Signature { ret, params })
    }

    /// Lit une déclaration C comme `const <type>char</type>* const* <name>ppNames</name>`.
    fn read_member(&self, node: Node, is_param: bool) -> Member {
        let (mut before, mut after) = (String::new(), String::new());
        let (mut base, mut name) = (String::new(), String::new());
        for child in node.children() {
            let text: String = child.descendants().filter(|n| n.is_text()).filter_map(|n| n.text()).collect();
            match child.tag_name().name() {
                "comment" => {}
                "type" => {
                    base = text;
                    before.push_str(" @ "); // repère : position du type dans la déclaration
                }
                "name" => name = text,
                _ if name.is_empty() => before.push_str(&text),
                _ => after.push_str(&text),
            }
        }

        let mut ty = CType::Base(base);
        let mut is_const = false;
        for token in before.replace('*', " * ").split_whitespace() {
            match token {
                "const" => is_const = true,
                "*" => {
                    ty = CType::Ptr { is_const, to: Box::new(ty) };
                    is_const = false;
                }
                _ => {}
            }
        }

        let lengths: Vec<u64> = after
            .split('[')
            .skip(1)
            .filter_map(|part| part.split(']').next())
            .filter_map(|len| {
                let len = len.trim();
                len.parse().ok().or_else(|| self.constants.get(len).map(|c| c.value as u64))
            })
            .collect();
        for (index, len) in lengths.iter().enumerate().rev() {
            // En C, un tableau passé en paramètre devient un pointeur.
            ty = if is_param && index == 0 {
                CType::Ptr { is_const, to: Box::new(ty) }
            } else {
                CType::Array(Box::new(ty), *len)
            };
        }

        Member {
            name,
            ty,
            fixed_value: node.attribute("values").map(String::from),
            bitfield: after.trim_start().starts_with(':'),
        }
    }

    /// Une fois tous les alias connus, rattache chaque constante au nom canonique de son type.
    fn link_owners(&mut self) {
        let mut constants = std::mem::take(&mut self.constants);
        for constant in constants.values_mut() {
            constant.owner = constant.owner.as_deref().map(|owner| self.canonical(owner));
        }
        self.constants = constants;
    }
}

/// Enfants d'un nom donné, sans ceux réservés à une autre API (Vulkan SC).
fn children<'a, 'i>(node: Node<'a, 'i>, tag: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children().filter(move |child| {
        child.has_tag_name(tag)
            && child.attribute("api").is_none_or(|apis| apis.split(',').any(|api| api == "vulkan"))
    })
}

fn child_text<'a>(node: Node<'a, '_>, tag: &'static str) -> Option<&'a str> {
    children(node, tag).next().and_then(|child| child.text())
}

/// Entiers tels que le registre les écrit : `12`, `-3`, `0x10`, `(~0U)`, `(~1ULL)`.
fn parse_c_integer(text: &str) -> Option<i128> {
    let text = text.trim().trim_start_matches('(').trim_end_matches(')');
    if let Some(inverted) = text.strip_prefix('~') {
        let mask = if inverted.ends_with("ULL") { u64::MAX as i128 } else { u32::MAX as i128 };
        return Some(!parse_c_integer(inverted)? & mask);
    }
    let digits = text.trim_end_matches(['U', 'L']);
    match digits.strip_prefix("0x") {
        Some(hex) => i128::from_str_radix(hex, 16).ok(),
        None => digits.parse().ok(),
    }
}
