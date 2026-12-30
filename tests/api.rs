#![allow(clippy::bool_assert_comparison)]

use roxmltree::*;

#[test]
fn error_size() {
    assert!(::std::mem::size_of::<Error>() <= 64);
}

#[test]
fn root_element_01() {
    let data = "\
<!-- comment -->
<e/>
";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    assert_eq!(node.tag_name().name(), "e");
}

#[test]
fn get_text_01() {
    let data = "\
<root>
    Text1
    <item>
        Text2
    </item>
    Text3
</root>
";

    let doc = Document::parse(data).unwrap();
    let root = doc.root_element();

    assert_eq!(root.text(), Some("\n    Text1\n    "));
    assert_eq!(root.tail(), None);

    let item = root.children().nth(1).unwrap();

    assert_eq!(item.text(), Some("\n        Text2\n    "));
    assert_eq!(item.tail(), Some("\n    Text3\n"));
}

#[test]
fn get_text_02() {
    let data = "<root>&apos;</root>";

    let doc = Document::parse(data).unwrap();
    let root = doc.root_element();

    assert_eq!(root.text(), Some("'"));
}

#[test]
fn api_01() {
    let data = "\
<e a:attr='a_ns' b:attr='b_ns' attr='no_ns' xmlns:b='http://www.ietf.org' \
    xmlns:a='http://www.w3.org' xmlns='http://www.uvic.ca'/>
";

    let doc = Document::parse(data).unwrap();
    let p = doc.root_element();

    assert_eq!(p.attributes().find(|a| a.namespace().is_none() && a.name() == "attr").map(|a| a.value()), Some("no_ns"));
    assert_eq!(p.has_attribute("attr"), true);

    assert_eq!(p.attribute(("http://www.w3.org", "attr")), Some("a_ns"));
    assert_eq!(p.has_attribute(("http://www.w3.org", "attr")), true);

    assert_eq!(p.attribute("attr2"), None);
    assert_eq!(p.has_attribute("attr2"), false);

    assert_eq!(p.attribute(("http://www.w2.org", "attr")), None);
    assert_eq!(p.has_attribute(("http://www.w2.org", "attr")), false);

    assert_eq!(p.attribute("b"), None);
    assert_eq!(p.has_attribute("b"), false);

    assert_eq!(p.attribute("xmlns"), None);
    assert_eq!(p.has_attribute("xmlns"), false);
}

#[test]
fn has_local_name() {
    let doc = Document::parse(r#"<root xmlns:foo="http://example.com/foo"><foo:bar foo:baz="qux"/></root>"#).unwrap();

    let node = doc.descendants().next_back().unwrap();

    assert_eq!(node.has_tag_name("bar"), true);

    assert_eq!(node.has_attribute("baz"), true);
    assert_eq!(node.attribute("baz"), Some("qux"));
}

#[test]
fn get_pi() {
    let data = "\
<?target value?>
<root/>
";

    let doc = Document::parse(data).unwrap();
    let node = doc.root().first_child().unwrap();
    assert_eq!(
        node.pi(),
        Some(PI {
            target: "target",
            value: Some("value")
        })
    );
}

#[test]
fn lookup_prefix_01() {
    let data = "<e xmlns:n1='http://www.w3.org' n1:a='b1'/>";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    assert_eq!(node.lookup_prefix("http://www.w3.org"), Some("n1"));
    assert_eq!(node.lookup_prefix("http://www.w4.org"), None);
}

#[test]
fn lookup_prefix_02() {
    let data = "<e xml:space='preserve'/>";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    assert_eq!(node.lookup_prefix(NS_XML_URI), Some("xml"));
}

#[test]
fn lookup_namespace_uri() {
    let data = "<e xmlns:n1='http://www.w3.org' xmlns='http://www.w4.org'/>";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    assert_eq!(
        node.lookup_namespace_uri(Some("n1")),
        Some("http://www.w3.org")
    );
    assert_eq!(node.lookup_namespace_uri(None), Some("http://www.w4.org"));
    assert_eq!(node.lookup_namespace_uri(Some("n2")), None);
}

#[cfg(feature = "positions")]
#[test]
fn text_pos_01() {
    let data = "\
<e a='b'>
    <!-- comment -->
    <p>Text</p>
</e>
";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    let attr = node.attribute_node("a").unwrap();

    assert_eq!(
        doc.text_pos_at(doc.root().range().start),
        TextPos::new(1, 1)
    );
    assert_eq!(doc.text_pos_at(doc.root().range().end), TextPos::new(5, 1));

    assert_eq!(doc.text_pos_at(node.range().start), TextPos::new(1, 1));
    assert_eq!(doc.text_pos_at(node.range().end), TextPos::new(4, 5));

    assert_eq!(doc.text_pos_at(attr.range().start), TextPos::new(1, 4));
    assert_eq!(doc.text_pos_at(attr.range().end), TextPos::new(1, 9));
    assert_eq!(doc.text_pos_at(attr.range_qname().start), TextPos::new(1, 4));
    assert_eq!(doc.text_pos_at(attr.range_qname().end), TextPos::new(1, 5));
    assert_eq!(doc.text_pos_at(attr.range_value().start), TextPos::new(1, 7));
    assert_eq!(doc.text_pos_at(attr.range_value().end), TextPos::new(1, 8));

    // first child is a text/whitespace, not a comment
    let comm = node.first_child().unwrap().next_sibling().unwrap();
    assert_eq!(doc.text_pos_at(comm.range().start), TextPos::new(2, 5));

    let p = comm.next_sibling().unwrap().next_sibling().unwrap();
    assert_eq!(doc.text_pos_at(p.range().start), TextPos::new(3, 5));

    let text = p.first_child().unwrap();
    assert_eq!(doc.text_pos_at(text.range().start), TextPos::new(3, 8));
}

#[cfg(feature = "positions")]
#[test]
fn text_pos_02() {
    let data = "<n1:e xmlns:n1='http://www.w3.org' n1:a='b'/>";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    let attr = node.attribute_node(("http://www.w3.org", "a")).unwrap();

    assert_eq!(doc.text_pos_at(node.range().start), TextPos::new(1, 1));

    assert_eq!(doc.text_pos_at(attr.range().start), TextPos::new(1, 36));
    assert_eq!(doc.text_pos_at(attr.range().end), TextPos::new(1, 44));
    assert_eq!(doc.text_pos_at(attr.range_qname().start), TextPos::new(1, 36));
    assert_eq!(doc.text_pos_at(attr.range_qname().end), TextPos::new(1, 40));
    assert_eq!(doc.text_pos_at(attr.range_value().start), TextPos::new(1, 42));
    assert_eq!(doc.text_pos_at(attr.range_value().end), TextPos::new(1, 43));
}

#[cfg(feature = "positions")]
#[test]
fn text_pos_03() {
    let data = "\
<!-- comment -->
<e/>
";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();

    assert_eq!(doc.text_pos_at(node.range().start), TextPos::new(2, 1));
    assert_eq!(doc.text_pos_at(node.range().end), TextPos::new(2, 5));
}

#[cfg(feature = "positions")]
#[test]
fn text_pos_04() {
    let data = "<n1:e xmlns:n1='http://www.w3.org' n1:a=''/>";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    let attr = node.attribute_node("a").unwrap();

    assert_eq!(doc.text_pos_at(attr.range().start), TextPos::new(1, 36));
    assert_eq!(doc.text_pos_at(attr.range().end), TextPos::new(1, 43));
    assert_eq!(doc.text_pos_at(attr.range_qname().start), TextPos::new(1, 36));
    assert_eq!(doc.text_pos_at(attr.range_qname().end), TextPos::new(1, 40));
    assert_eq!(doc.text_pos_at(attr.range_value().start), TextPos::new(1, 42));
    assert_eq!(doc.text_pos_at(attr.range_value().end), TextPos::new(1, 42));
}

#[cfg(feature = "positions")]
#[test]
fn text_pos_05() {
    let data = "<n1:e xmlns:n1='http://www.w3.org' n1:a  =   'b'/>";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    let attr = node.attribute_node("a").unwrap();

    assert_eq!(doc.text_pos_at(attr.range().start), TextPos::new(1, 36));
    assert_eq!(doc.text_pos_at(attr.range().end), TextPos::new(1, 49));
    assert_eq!(doc.text_pos_at(attr.range_qname().start), TextPos::new(1, 36));
    assert_eq!(doc.text_pos_at(attr.range_qname().end), TextPos::new(1, 40));
    assert_eq!(doc.text_pos_at(attr.range_value().start), TextPos::new(1, 47));
    assert_eq!(doc.text_pos_at(attr.range_value().end), TextPos::new(1, 48));
}

#[cfg(feature = "positions")]
#[test]
fn text_pos_06() {
    //              0         1         2         3         4         5         6         7         8         9        10        11        12        13        14        15        16        17        18        19        20        21        22        23        24        25        26
    let data = "<e a                                                                                                    =                                                                                                                                                                'b'/>";

    let doc = Document::parse(data).unwrap();
    let node = doc.root_element();
    let attr = node.attribute_node("a").unwrap();

    assert_eq!(doc.text_pos_at(attr.range().start), TextPos::new(1, 4));
    assert_eq!(doc.text_pos_at(attr.range().end), TextPos::new(1, 269));
    assert_eq!(doc.text_pos_at(attr.range_qname().start), TextPos::new(1, 4));
    assert_eq!(doc.text_pos_at(attr.range_qname().end), TextPos::new(1, 5));
    assert_eq!(doc.text_pos_at(attr.range_value().start), TextPos::new(1, 267));
    assert_eq!(doc.text_pos_at(attr.range_value().end), TextPos::new(1, 268));
    assert_eq!(&data[attr.range_value()], "b");
}

#[cfg(feature = "positions")]
#[test]
fn text_pos_07() {
    // A qname longer than u16::MAX bytes and more than u8::MAX bytes around the equal sign.
    let name = format!("n:{}", "a".repeat(70_000));
    let data = format!(
        "<e xmlns:n='http://www.w3.org' {}{}={}\"value\"/>",
        name,
        " ".repeat(300),
        " ".repeat(300)
    );

    let doc = Document::parse(&data).unwrap();
    let attr = doc.root_element().attributes().next().unwrap();

    assert_eq!(&data[attr.range_qname()], name);
    assert_eq!(&data[attr.range_value()], "value");
}

#[test]
fn next_sibling_element_01() {
    let data = "<root><a/><b/><c/></root>";

    let doc = roxmltree::Document::parse(data).unwrap();

    let root = doc.root_element();
    let a = root.first_element_child().unwrap();
    let b = a.next_sibling_element().unwrap();
    let c = b.next_sibling_element().unwrap();
    assert!(c.next_sibling_element().is_none());

    assert_eq!(root.tag_name().name(), "root");
    assert_eq!(a.tag_name().name(), "a");
    assert_eq!(b.tag_name().name(), "b");
    assert_eq!(c.tag_name().name(), "c");
}

#[test]
fn next_prev_element_01() {
    let data = "<root><a/><b/><c/></root>";

    let doc = roxmltree::Document::parse(data).unwrap();

    let root = doc.root_element();
    let c = root.last_element_child().unwrap();
    let b = c.prev_sibling_element().unwrap();
    let a = b.prev_sibling_element().unwrap();
    assert!(a.prev_sibling_element().is_none());

    assert_eq!(root.tag_name().name(), "root");
    assert_eq!(a.tag_name().name(), "a");
    assert_eq!(b.tag_name().name(), "b");
    assert_eq!(c.tag_name().name(), "c");
}

#[test]
fn nodes_document_order() {
    let data = "<root><a/><b/><c/></root>";

    let doc = roxmltree::Document::parse(data).unwrap();
    let root = doc.root_element();
    let a = root.first_element_child().unwrap();
    let b = a.next_sibling_element().unwrap();
    let c = b.next_sibling_element().unwrap();

    let mut elems = [&b, &c, &a];
    elems.sort_unstable();
    assert!(elems[0] == &a);
    assert!(elems[1] == &b);
    assert!(elems[2] == &c);
}

#[test]
fn lifetimes() {
    fn f<'a, 'd, F, R>(doc: &'a roxmltree::Document<'d>, fun: F) -> R
    where
        F: Fn(&'a roxmltree::Document<'d>) -> R,
    {
        fun(doc)
    }

    let doc = roxmltree::Document::parse("<e xmlns='http://www.w3.org'/>").unwrap();

    let _ = f(&doc, |d| d.root());
    let _ = f(&doc, |d| d.root().document());
    let _ = f(&doc, |d| d.root().tag_name());
    let _ = f(&doc, |d| d.root().tag_name().namespace());
    let _ = f(&doc, |d| d.root().tag_name().name());
    let _ = f(&doc, |d| d.root().default_namespace());
    let _ = f(&doc, |d| d.root().lookup_prefix(""));
    let _ = f(&doc, |d| d.root().lookup_namespace_uri(None));
    let _ = f(&doc, |d| d.root().attribute("a"));
    let _ = f(&doc, |d| d.root().attribute_node("a"));
    let _ = f(&doc, |d| d.root().attributes());
    let _ = f(&doc, |d| d.root().namespaces());
    let _ = f(&doc, |d| d.root().text());
    let _ = f(&doc, |d| d.root().tail());
    let _ = f(&doc, |d| d.root().pi());
}

#[test]
fn tag_name_lifetime() {
    fn get_tag_name<'a, 'input>(node: &'a Node<'a, 'input>) -> &'input str {
        node.tag_name().name()
    }

    let data = "<e xmlns='http://www.w3.org' />";
    let doc = roxmltree::Document::parse(data).unwrap();
    let root = doc.root_element();
    assert_eq!(get_tag_name(&root), "e");
}

#[test]
fn entity_resolver_works() {
    let text = r#"<!DOCTYPE foo [<!ENTITY bar SYSTEM "baz.xml">]> <qux>&bar;</qux>"#.to_owned();

    let entity = r#"<?xml version="1.0"?><foobar/>"#.to_owned();

    let entity_resolver =
        |_pub_id: Option<&str>, _uri: &str| Ok(Some(&*entity));

    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        entity_resolver: Some(&entity_resolver),
        ..Default::default()
    };

    let doc = roxmltree::Document::parse_with_options(&text, opts).unwrap();

    assert!(
        doc.root_element()
            .children()
            .next()
            .unwrap()
            .has_tag_name("foobar")
    );
}

#[test]
fn deeply_nested_elements() {
    const DEPTH: usize = 200_000;
    let text = format!("{}{}", "<a>".repeat(DEPTH), "</a>".repeat(DEPTH));
    let doc = Document::parse(&text).unwrap();
    assert_eq!(doc.descendants().filter(|n| n.is_element()).count(), DEPTH);
}

#[test]
fn too_many_attributes_on_one_element() {
    let mut text = String::from("<e");
    for i in 0..=u16::MAX as u32 {
        text.push_str(&format!(" a{i}='1'"));
    }
    text.push_str("/>");
    let err = Document::parse(&text).unwrap_err();
    assert_eq!(err, Error::AttributesLimitReached);
}

#[test]
fn empty_dtd_is_rejected_by_default() {
    assert_eq!(Document::parse("<!DOCTYPE p><p/>").unwrap_err(), Error::DtdDetected);
    assert_eq!(Document::parse("<!DOCTYPE p []><p/>").unwrap_err(), Error::DtdDetected);
}

#[test]
fn prefixed_xmlns_is_an_attribute() {
    let doc = Document::parse("<e xmlns:p='urn:p' p:xmlns='value'/>").unwrap();
    let e = doc.root_element();
    assert_eq!(e.tag_name().namespace(), None);
    assert_eq!(e.attribute(("urn:p", "xmlns")), Some("value"));
}

#[test]
fn prefixed_xmlns_can_coexist_with_a_default_namespace() {
    let data = "<e xmlns='urn:e' xmlns:p='urn:p' p:xmlns='a' q:xmlns='b' xmlns:q='urn:q'/>";
    let doc = Document::parse(data).unwrap();
    let e = doc.root_element();
    assert_eq!(e.tag_name().namespace(), Some("urn:e"));
    assert_eq!(e.attribute(("urn:p", "xmlns")), Some("a"));
    assert_eq!(e.attribute(("urn:q", "xmlns")), Some("b"));
}

#[test]
fn duplicated_default_namespace() {
    let err = Document::parse("<e xmlns='a' xmlns='b'/>").unwrap_err();
    assert_eq!(err, Error::DuplicatedNamespace(String::new(), TextPos::new(1, 14)));
    assert_eq!(err.to_string(), "the default namespace at 1:14 is already defined");
}

#[test]
fn duplicated_default_namespace_from_an_entity() {
    let data = "<!DOCTYPE r [<!ENTITY c '<c xmlns=\"1\" xmlns=\"2\"/>'>]><r>&c;</r>";
    let opt = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let err = Document::parse_with_options(data, opt).unwrap_err();
    assert!(matches!(err, Error::DuplicatedNamespace(ref name, _) if name.is_empty()));
}

#[test]
fn inherited_namespaces_are_shadowed_by_own_declarations() {
    let data = "<r xmlns='d1' xmlns:a='a1' xmlns:b='b1'><c xmlns='d2' xmlns:b='b2'/></r>";
    let doc = Document::parse(data).unwrap();
    let c = doc.root_element().first_element_child().unwrap();
    let ns: Vec<_> = c.namespaces().map(|ns| (ns.name(), ns.uri())).collect();
    assert_eq!(ns, [(None, "d2"), (Some("b"), "b2"), (Some("a"), "a1")]);
}

#[test]
fn namespaces_are_inherited_through_several_levels() {
    let data = "<r xmlns:a='a1'><m xmlns:b='b1'><c xmlns:a='a2' xmlns:d='d1'/></m></r>";
    let doc = Document::parse(data).unwrap();
    let c = doc.descendants().find(|n| n.has_tag_name("c")).unwrap();
    let ns: Vec<_> = c.namespaces().map(|ns| (ns.name(), ns.uri())).collect();
    assert_eq!(
        ns,
        [(Some("a"), "a2"), (Some("d"), "d1"), (Some("b"), "b1")]
    );
}

#[test]
fn an_empty_default_namespace_shadows_the_inherited_one() {
    let data = "<r xmlns='d1' xmlns:a='a1'><c xmlns=''/></r>";
    let doc = Document::parse(data).unwrap();
    let c = doc.root_element().first_element_child().unwrap();
    let ns: Vec<_> = c.namespaces().map(|ns| (ns.name(), ns.uri())).collect();
    assert_eq!(ns, [(None, ""), (Some("a"), "a1")]);
}

#[test]
fn declaring_only_the_xml_prefix_keeps_the_inherited_namespaces() {
    let data = "<r xmlns:a='a1'><c xmlns:xml='http://www.w3.org/XML/1998/namespace'/></r>";
    let doc = Document::parse(data).unwrap();
    let c = doc.root_element().first_element_child().unwrap();
    let ns: Vec<_> = c.namespaces().map(|ns| (ns.name(), ns.uri())).collect();
    assert_eq!(ns, [(Some("a"), "a1")]);
}

#[test]
fn same_local_name_under_different_namespaces_is_not_duplicated() {
    let data = "<e xmlns:a='A' xmlns:b='B' a:x='1' b:x='2' x='3'/>";
    let doc = Document::parse(data).unwrap();
    let attrs: Vec<_> = doc
        .root_element()
        .attributes()
        .map(|a| (a.namespace(), a.name()))
        .collect();
    assert_eq!(attrs, [(Some("A"), "x"), (Some("B"), "x"), (None, "x")]);
}

#[test]
fn duplicated_attributes_with_equal_local_names_are_found() {
    for (data, local_name) in [
        // The same prefix.
        ("<e xmlns:p='u' p:x='1' p:x='2'/>", "x"),
        // The xml prefix.
        ("<e xml:lang='en' xml:lang='de'/>", "lang"),
        // Two prefixes for one URI, equal only after a character reference.
        ("<e xmlns:a='A' xmlns:b='&#65;' a:x='1' b:x='2'/>", "x"),
    ] {
        let err = Document::parse(data).unwrap_err();
        assert!(
            matches!(err, Error::DuplicatedAttribute(ref name, _) if name == local_name),
            "{data}: {err:?}"
        );
    }
}

fn declarations(range: std::ops::Range<usize>, uri: &str) -> String {
    range.map(|i| format!(" xmlns:n{}='{}{}'", i, uri, i)).collect()
}

#[test]
fn prefixes_in_and_after_long_lists() {
    // The lists on the way have more and fewer entries than are scanned for a prefix.
    for count in [10, 63, 64, 65, 200] {
        let text = format!(
            "<r{}><n1:a/><b xmlns:n1='x' xmlns='d'><n1:c/><d/><n2:e xmlns:n2='y' n1:f=''/><n2:g/></b><n1:h/><n2:i/><j/></r>",
            declarations(0..count, "u")
        );
        let doc = Document::parse(&text).unwrap();
        let names: Vec<_> = doc
            .descendants()
            .filter(|n| n.is_element())
            .map(|n| (n.tag_name().name(), n.tag_name().namespace()))
            .collect();
        assert_eq!(
            names,
            [
                ("r", None),
                ("a", Some("u1")),
                ("b", Some("d")),
                ("c", Some("x")),
                ("d", Some("d")),
                ("e", Some("y")),
                ("g", Some("u2")),
                ("h", Some("u1")),
                ("i", Some("u2")),
                ("j", None),
            ]
        );
        assert!(doc.descendants().any(|n| n.has_attribute(("x", "f"))));

        // Not in scope any more.
        let text = format!("<r><a{}/><n1:b/></r>", declarations(0..count, "u"));
        let err = Document::parse(&text).unwrap_err();
        assert!(matches!(err, Error::UnknownNamespace(prefix, _) if prefix == "n1"));
        let text = format!(
            "<r{}><a xmlns:z='u'/><z:b/></r>",
            declarations(0..count, "u")
        );
        let err = Document::parse(&text).unwrap_err();
        assert!(matches!(err, Error::UnknownNamespace(prefix, _) if prefix == "z"));
    }
}

#[test]
fn repeated_declaration_at_the_limit() {
    // One more namespace would be too many, but the prefix is a repeated one.
    let text = format!(
        "<r{} xmlns:n0='other'/>",
        declarations(0..u16::MAX as usize, "u")
    );
    let err = Document::parse(&text).unwrap_err();
    assert!(matches!(err, Error::DuplicatedNamespace(prefix, _) if prefix == "n0"));
}

#[test]
fn duplicates_among_many_attributes() {
    for count in [10, 100] {
        let attributes: String = (0..count).map(|i| format!(" a{}=''", i)).collect();
        let parse = |more: &str| {
            let text = format!("<r xmlns:p='u' xmlns:q='u' xmlns:s='v'{}{}/>", attributes, more);
            Document::parse(&text).map(|doc| doc.root_element().attributes().len())
        };
        assert_eq!(parse(" p:a1='' s:a1=''"), Ok(count + 2));
        for more in [" a1=''", " p:x='' q:x='' z:y=''"] {
            let err = parse(more).unwrap_err();
            assert!(matches!(err, Error::DuplicatedAttribute(..)), "{:?}", err);
        }
    }
}

/// Each of these takes minutes if it is quadratic.
#[test]
fn many_namespaces_and_attributes() {
    let count = 65_000;
    let long = declarations(0..count, "u");

    // Finding a prefix.
    let text = format!("<r{}>{}</r>", long, "<n64999:a n64998:b=''/>".repeat(200_000));
    assert_eq!(Document::parse(&text).unwrap().descendants().count(), 200_002);

    // Declaring and shadowing many prefixes.
    let shadowing = format!("<a{}/>", declarations(0..count / 2, "v"));
    let text = format!("<r{}>{}</r>", declarations(0..count / 2, "u"), shadowing.repeat(40));
    let doc = Document::parse(&text).unwrap();
    assert_eq!(doc.root_element().last_child().unwrap().namespaces().len(), count / 2);

    // Attributes, without and with a namespace.
    let attributes: String = (0..count).map(|i| format!(" a{}=''", i)).collect();
    let text = format!("<r>{}</r>", format!("<a{}/>", attributes).repeat(20));
    Document::parse(&text).unwrap();
    let attributes: String = (0..count).map(|i| format!(" n{}:a=''", i)).collect();
    Document::parse(&format!("<r{}><a{}/></r>", long, attributes)).unwrap();
}
