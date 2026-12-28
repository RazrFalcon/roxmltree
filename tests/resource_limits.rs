#![forbid(unsafe_code)]
use roxmltree::{Document, Error, ParsingOptions, NS_XML_URI};

fn options<'input>(namespaces: u32, attributes: u32) -> ParsingOptions<'input> {
    ParsingOptions {
        nodes_limit: 8,
        namespace_bindings_limit: namespaces,
        attributes_per_element_limit: attributes,
        ..ParsingOptions::default()
    }
}

fn namespace_error(xml: &str, limit: u32) {
    assert_eq!(
        Document::parse_with_options(xml, options(limit, u32::MAX)).unwrap_err(),
        Error::NamespacesLimitReached,
    );
}

fn attribute_error(xml: &str, limit: u32) {
    assert_eq!(
        Document::parse_with_options(xml, options(u32::MAX, limit)).unwrap_err(),
        Error::AttributesLimitReached,
    );
}

#[test]
fn implicit_xml_binding_counts_towards_the_limit() {
    namespace_error("<r/>", 0);
    let doc = Document::parse_with_options("<r xml:lang='en'/>", options(1, 1)).unwrap();
    assert_eq!(
        doc.root_element().attribute((NS_XML_URI, "lang")),
        Some("en")
    );
}

#[test]
fn explicit_binding_has_an_exact_boundary() {
    let xml = "<r xmlns:p='P'/>";
    namespace_error(xml, 1);
    let doc = Document::parse_with_options(xml, options(2, 1)).unwrap();
    assert_eq!(
        doc.root_element().lookup_namespace_uri(Some("p")),
        Some("P")
    );
}

#[test]
fn inherited_references_and_reused_values_are_counted() {
    let xml = "<r xmlns:p='P'><c xmlns:q='Q'/><d xmlns:q='Q'/></r>";
    namespace_error(xml, 5);
    let doc = Document::parse_with_options(xml, options(6, 1)).unwrap();
    for child in doc.root_element().children() {
        assert_eq!(child.namespaces().len(), 2);
        assert_eq!(child.lookup_namespace_uri(Some("p")), Some("P"));
        assert_eq!(child.lookup_namespace_uri(Some("q")), Some("Q"));
    }
}

#[test]
fn reused_parent_ranges_are_not_charged_again() {
    let xml = "<r xmlns:p='P'><c/><d xmlns:xml='http://www.w3.org/XML/1998/namespace'/></r>";
    let doc = Document::parse_with_options(xml, options(2, 1)).unwrap();
    for child in doc.root_element().children() {
        assert_eq!(child.lookup_namespace_uri(Some("p")), Some("P"));
        assert_eq!(child.namespaces().len(), 1);
    }
    namespace_error(xml, 1);
}

#[test]
fn own_declarations_shadow_before_copying() {
    let xml = "<r xmlns='D' xmlns:p='P'><c xmlns='' xmlns:p='Q'/></r>";
    namespace_error(xml, 4);
    let doc = Document::parse_with_options(xml, options(5, 2)).unwrap();
    let child = doc.root_element().first_element_child().unwrap();
    assert_eq!(child.default_namespace(), Some(""));
    assert_eq!(child.lookup_namespace_uri(Some("p")), Some("Q"));
    assert_eq!(child.namespaces().len(), 2);
}

#[test]
fn every_attribute_token_branch_counts() {
    let xml =
        "<r a='1' xmlns:p='P' xmlns='D' xmlns:xml='http://www.w3.org/XML/1998/namespace' p:b='2'/>";
    attribute_error(xml, 4);
    let doc = Document::parse_with_options(xml, options(3, 5)).unwrap();
    assert_eq!(doc.root_element().attribute("a"), Some("1"));
    assert_eq!(doc.root_element().attribute(("P", "b")), Some("2"));
    assert_eq!(doc.root_element().namespaces().len(), 2);
}

#[test]
fn zero_attributes_allows_an_attribute_free_element() {
    Document::parse_with_options("<r><c/></r>", options(1, 0)).unwrap();
    attribute_error("<r a='1'/>", 0);
    attribute_error("<r xmlns:p='P'/>", 0);
    attribute_error("<r xmlns='D'/>", 0);
    attribute_error("<r xmlns:xml='http://www.w3.org/XML/1998/namespace'/>", 0);
}

#[test]
fn attribute_count_resets_for_each_element() {
    let xml = "<r a='1'><c b='2'/><d xmlns:q='Q'/></r>";
    let doc = Document::parse_with_options(xml, options(2, 1)).unwrap();
    assert_eq!(doc.descendants().count(), 4);
    assert_eq!(
        doc.root_element()
            .first_element_child()
            .unwrap()
            .attribute("b"),
        Some("2")
    );
}

#[test]
fn internal_entity_elements_use_the_same_limits() {
    let xml = "<!DOCTYPE r [<!ENTITY e '<c xmlns:q=\"Q\" b=\"2\"/>'>]><r xmlns:p='P'>&e;</r>";
    let make_options = |namespaces, attributes| ParsingOptions {
        allow_dtd: true,
        ..options(namespaces, attributes)
    };
    assert_eq!(
        Document::parse_with_options(xml, make_options(3, 2)).unwrap_err(),
        Error::NamespacesLimitReached,
    );
    assert_eq!(
        Document::parse_with_options(xml, make_options(4, 1)).unwrap_err(),
        Error::AttributesLimitReached,
    );
    let doc = Document::parse_with_options(xml, make_options(4, 2)).unwrap();
    let child = doc.root_element().first_element_child().unwrap();
    assert_eq!(child.attribute("b"), Some("2"));
    assert_eq!(child.lookup_namespace_uri(Some("p")), Some("P"));
}

#[test]
fn defaults_remain_permissive_and_visible_in_debug() {
    let options = ParsingOptions::default();
    assert_eq!(options.namespace_bindings_limit, u32::MAX);
    assert_eq!(options.attributes_per_element_limit, u32::MAX);
    let debug = format!("{options:?}");
    assert!(debug.contains("namespace_bindings_limit: 4294967295"));
    assert!(debug.contains("attributes_per_element_limit: 4294967295"));
    let doc = Document::parse_with_options("<r xmlns:p='P'><c xmlns:q='Q'/></r>", options).unwrap();
    assert_eq!(
        doc.root_element()
            .first_element_child()
            .unwrap()
            .namespaces()
            .len(),
        2
    );
}

#[test]
fn incomplete_entity_attributes_share_the_pending_budget() {
    let xml = r#"<!DOCTYPE r [<!ENTITY e '<x a="1"'>]><r>&e;<c b='2'/></r>"#;
    let opt = ParsingOptions {
        allow_dtd: true,
        ..options(1, 1)
    };
    assert_eq!(
        Document::parse_with_options(xml, opt).unwrap_err(),
        Error::AttributesLimitReached,
    );

    let doc = Document::parse_with_options("<r><c a='1'/></r>", options(1, 1)).unwrap();
    assert_eq!(
        doc.root_element()
            .first_element_child()
            .unwrap()
            .attribute("a"),
        Some("1"),
    );
}
