//! Character references. A name that is not known stays as it was written, so nothing is lost.

const LATIN: &str = "nbsp iexcl cent pound curren yen brvbar sect uml copy ordf laquo not shy reg macr deg plusmn sup2 sup3 \
acute micro para middot cedil sup1 ordm raquo frac14 frac12 frac34 iquest Agrave Aacute Acirc Atilde Auml Aring AElig \
Ccedil Egrave Eacute Ecirc Euml Igrave Iacute Icirc Iuml ETH Ntilde Ograve Oacute Ocirc Otilde Ouml times Oslash Ugrave \
Uacute Ucirc Uuml Yacute THORN szlig agrave aacute acirc atilde auml aring aelig ccedil egrave eacute ecirc euml igrave \
iacute icirc iuml eth ntilde ograve oacute ocirc otilde ouml divide oslash ugrave uacute ucirc uuml yacute thorn yuml";

const OTHERS: &str = "amp & lt < gt > quot \" apos ' ndash – mdash — lsquo ‘ rsquo ’ sbquo ‚ ldquo “ rdquo ” bdquo „ \
dagger † Dagger ‡ bull • hellip … permil ‰ prime ′ Prime ″ lsaquo ‹ rsaquo › euro € trade ™ larr ← uarr ↑ rarr → darr ↓ \
harr ↔ lArr ⇐ rArr ⇒ hArr ⇔ minus − le ≤ ge ≥ ne ≠ asymp ≈ equiv ≡ infin ∞ sum ∑ prod ∏ radic √ int ∫ part ∂ nabla ∇ \
isin ∈ notin ∉ sub ⊂ sup ⊃ sube ⊆ supe ⊇ cup ∪ cap ∩ and ∧ or ∨ forall ∀ exist ∃ empty ∅ lang ⟨ rang ⟩ lceil ⌈ rceil ⌉ \
lfloor ⌊ rfloor ⌋ sdot ⋅ lowast ∗ oplus ⊕ otimes ⊗ perp ⊥ alpha α beta β gamma γ delta δ epsilon ε zeta ζ eta η theta θ \
iota ι kappa κ lambda λ mu μ nu ν xi ξ omicron ο pi π rho ρ sigma σ tau τ upsilon υ phi φ chi χ psi ψ omega ω Gamma Γ \
Delta Δ Theta Θ Lambda Λ Xi Ξ Pi Π Sigma Σ Phi Φ Psi Ψ Omega Ω check ✓ cross ✗ star ☆ starf ★ OElig Œ oelig œ Scaron Š \
scaron š Yuml Ÿ fnof ƒ circ ˆ tilde ˜ excl ! num # dollar $ percnt % lpar ( rpar ) ast * plus + comma , period . sol / colon : semi ; \
equals = quest ? commat @ lsqb [ lbrack [ bsol \\ rsqb ] rbrack ] Hat ^ lowbar _ grave ` lcub { lbrace { verbar | vert | \
rcub } rbrace } ensp \u{2002} emsp \u{2003} thinsp \u{2009} zwnj \u{200c} zwj \u{200d} lrm \u{200e} rlm \u{200f}";

/// The names that a browser also reads without their semicolon.
const BARE: [&str; 6] = ["amp", "lt", "gt", "quot", "nbsp", "copy"];

fn named(name: &str) -> Option<char> {
    let mut words = OTHERS.split_ascii_whitespace();
    while let (Some(have), Some(letter)) = (words.next(), words.next()) {
        if have == name {
            return letter.chars().next();
        }
    }
    let at = LATIN.split_ascii_whitespace().position(|have| have == name)?;
    char::from_u32(0xa0 + at as u32)
}

fn numbered(digits: &str, base: u32) -> Option<char> {
    const WINDOWS: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";
    let number = u32::from_str_radix(digits, base).ok()?;
    match number {
        0x80..=0x9f => WINDOWS.chars().nth(number as usize - 0x80),
        0 => None,
        _ => char::from_u32(number),
    }
}

/// One reference at the start of `text`: its letter and its length.
fn reference(text: &str, in_attribute: bool) -> Option<(char, usize)> {
    let body = &text[1..];
    if let Some(number) = body.strip_prefix('#') {
        let (digits, base, skip) = match number.strip_prefix(['x', 'X']) {
            Some(hex) => (hex, 16, 3),
            None => (number, 10, 2),
        };
        let end = digits.find(|c: char| !c.is_digit(base)).unwrap_or(digits.len());
        let semicolon = usize::from(digits[end..].starts_with(';'));
        return numbered(&digits[..end], base).map(|c| (c, skip + end + semicolon));
    }
    let end = body.bytes().take(32).position(|b| !b.is_ascii_alphanumeric()).unwrap_or(body.len().min(32));
    let name = body.get(..end)?;
    let after = body.get(end..)?;
    if after.starts_with(';') {
        return named(name).map(|c| (c, end + 2));
    }
    if in_attribute && after.starts_with('=') {
        return None;
    }
    BARE.contains(&name).then(|| named(name)).flatten().map(|c| (c, end + 1))
}

/// The text with its references read.
pub fn decode(text: &str, in_attribute: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match reference(rest, in_attribute) {
            Some((letter, length)) => {
                out.push(letter);
                rest = &rest[length..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}
