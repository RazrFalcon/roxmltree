use roxmltree::{Document, Error, ParsingOptions};

fn parse_with_limits(
    text: &str,
    nodes: u32,
    attributes: u32,
    namespaces: u32,
) -> Result<Document<'_>, Error> {
    Document::parse_with_options(
        text,
        ParsingOptions {
            nodes_limit: nodes,
            attributes_limit: attributes,
            namespaces_limit: namespaces,
            ..Default::default()
        },
    )
}

#[test]
fn nodes() {
    const COUNT: u32 = 100;

    let text = format!("<r>{}</r>", "<a/>".repeat(COUNT as usize));

    let doc = parse_with_limits(&text, COUNT + 2, u16::MAX as u32, u32::MAX).unwrap();

    assert_eq!(
        doc.descendants().filter(|node| node.is_element()).count(),
        COUNT as usize + 1
    );

    let err = parse_with_limits(&text, COUNT + 1, u16::MAX as u32, u32::MAX).unwrap_err();

    assert_eq!(err, Error::NodesLimitReached);
}

#[test]
fn attributes() {
    const COUNT: u32 = 100;

    let mut text = "<e".to_owned();
    for i in 0..COUNT {
        text.push_str(&format!(" a{i}='{i}'"));
    }
    text.push_str("/>");

    let doc = parse_with_limits(&text, u32::MAX, COUNT, u32::MAX).unwrap();

    assert_eq!(doc.root_element().attributes().count(), COUNT as usize);

    let err = parse_with_limits(&text, u32::MAX, COUNT - 1, u32::MAX).unwrap_err();

    assert_eq!(err, Error::AttributesLimitReached);

    parse_with_limits("<e/>", u32::MAX, 0, u32::MAX).unwrap();

    let err = parse_with_limits("<e a=''/>", u32::MAX, 0, u32::MAX).unwrap_err();

    assert_eq!(err, Error::AttributesLimitReached);
}

#[test]
fn attributes_per_element() {
    const ELEMENT_COUNT: u32 = 100;
    const ATTRIBUTE_COUNT: u32 = 100;
    const COUNT: u32 = ELEMENT_COUNT * ATTRIBUTE_COUNT;

    let mut text = "<r>".to_owned();
    for _ in 0..ELEMENT_COUNT {
        text.push_str("<e");

        for i in 0..ATTRIBUTE_COUNT {
            text.push_str(&format!(" a{i}='{i}'"));
        }

        text.push_str(" />");
    }
    text.push_str("</r>");

    let doc = parse_with_limits(&text, u32::MAX, ATTRIBUTE_COUNT, u32::MAX).unwrap();

    assert_eq!(
        doc.descendants().flat_map(|node| node.attributes()).count(),
        COUNT as usize
    );

    let err = parse_with_limits(&text, u32::MAX, ATTRIBUTE_COUNT - 1, u32::MAX).unwrap_err();

    assert_eq!(err, Error::AttributesLimitReached);
}

#[test]
fn namespaces() {
    const ROOT_COUNT: u32 = 100;
    const CHILD_COUNT: u32 = 100;
    const COUNT: u32 = ROOT_COUNT + CHILD_COUNT * (ROOT_COUNT + 1);

    let mut text = "<r".to_owned();
    for i in 0..ROOT_COUNT {
        text.push_str(&format!(" xmlns:p{i}='u'"));
    }
    text.push('>');
    text.push_str(&"<a xmlns:q='u'/>".repeat(CHILD_COUNT as usize));
    text.push_str("</r>");

    let doc = parse_with_limits(&text, u32::MAX, u16::MAX as u32, COUNT + 1).unwrap();

    assert_eq!(
        doc.descendants().flat_map(|node| node.namespaces()).count(),
        COUNT as usize
    );

    let err = parse_with_limits(&text, u32::MAX, u16::MAX as u32, COUNT).unwrap_err();

    assert_eq!(err, Error::NamespacesLimitReached);
}

#[test]
fn namespaces_reuse_parent() {
    const ROOT_COUNT: u32 = 100;
    const CHILD_COUNT: u32 = 100;
    const COUNT: u32 = ROOT_COUNT + CHILD_COUNT * ROOT_COUNT;

    let mut text = "<r".to_owned();
    for i in 0..ROOT_COUNT {
        text.push_str(&format!(" xmlns:p{i}='u'"));
    }
    text.push('>');
    text.push_str(&"<a/>".repeat(CHILD_COUNT as usize));
    text.push_str("</r>");

    let doc = parse_with_limits(&text, u32::MAX, u16::MAX as u32, ROOT_COUNT + 1).unwrap();

    assert_eq!(
        doc.descendants().flat_map(|node| node.namespaces()).count(),
        COUNT as usize
    );
}

#[test]
fn attributes_and_namespaces() {
    const ROOT_COUNT: u32 = 100;
    const CHILD_COUNT: u32 = 100;
    const COUNT: u32 = ROOT_COUNT + CHILD_COUNT * (ROOT_COUNT + 1);
    const ATTRIBUTE_COUNT: u32 = 1000;

    let mut text = "<r".to_owned();
    for i in 0..ROOT_COUNT {
        text.push_str(&format!(" xmlns:p{i}='u'"));
    }
    text.push('>');
    for _ in 0..CHILD_COUNT {
        text.push_str("<a xmlns:q='u'");

        for i in 0..ATTRIBUTE_COUNT {
            text.push_str(&format!(" a{i}='{i}'"));
        }

        text.push_str(" />");
    }
    text.push_str("</r>");

    let doc = parse_with_limits(&text, u32::MAX, ATTRIBUTE_COUNT, COUNT + 1).unwrap();

    assert_eq!(
        doc.descendants().flat_map(|node| node.namespaces()).count(),
        COUNT as usize
    );
    assert_eq!(
        doc.descendants().flat_map(|node| node.attributes()).count(),
        CHILD_COUNT as usize * ATTRIBUTE_COUNT as usize
    );

    let err = parse_with_limits(&text, u32::MAX, ATTRIBUTE_COUNT, COUNT).unwrap_err();

    assert_eq!(err, Error::NamespacesLimitReached);

    let err = parse_with_limits(&text, u32::MAX, ATTRIBUTE_COUNT - 1, COUNT + 1).unwrap_err();

    assert_eq!(err, Error::AttributesLimitReached);
}

#[test]
fn deeply_nested_below() {
    const DEPTH: usize = u16::MAX as usize + 1;

    let text = format!("{}{}", "<a>".repeat(DEPTH), "</a>".repeat(DEPTH));

    let doc = Document::parse(&text).unwrap();

    assert_eq!(
        doc.descendants().filter(|node| node.is_element()).count(),
        DEPTH
    );
}

#[test]
fn deeply_nested_above() {
    const DEPTH: usize = u16::MAX as usize + 2;

    let text = format!("{}{}", "<a>".repeat(DEPTH), "</a>".repeat(DEPTH));

    let err = Document::parse(&text).unwrap_err();

    assert_eq!(err, Error::NodesLimitReached);
}

#[test]
fn prefix_uri_combinations_below() {
    const COUNT: usize = u16::MAX as usize;

    let mut text = "<r".to_owned();
    for i in 0..COUNT {
        text.push_str(&format!(" xmlns:p{i}='u{i}'"));
    }
    text.push_str("/>");

    let doc = Document::parse(&text).unwrap();

    assert_eq!(doc.root_element().namespaces().count(), COUNT);
}

#[test]
fn prefix_uri_combinations_above() {
    const COUNT: usize = u16::MAX as usize + 1;

    let mut text = "<r".to_owned();
    for i in 0..COUNT {
        text.push_str(&format!(" xmlns:p{i}='u{i}'"));
    }
    text.push_str("/>");

    let err = Document::parse(&text).unwrap_err();

    assert_eq!(err, Error::NamespacesLimitReached);
}
