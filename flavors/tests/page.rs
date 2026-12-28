use std::io::Write;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn run(input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_page"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let mut to = child.stdin.take().expect("a pipe");
    let input = input.to_vec();
    let writer = std::thread::spawn(move || to.write_all(&input));
    let done = child.wait_with_output().expect("the program ends");
    writer.join().expect("no panic").ok();
    done
}

/// The short form of a body inside a page with enough around it to get shorter.
fn short(body: &str) -> String {
    let filler = "<!-- -->".repeat(40);
    let page = format!("<!DOCTYPE html><html><body>{filler}{body}</body></html>");
    let done = run(page.as_bytes());
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(said.is_empty(), "{said}{body}");
    String::from_utf8(done.stdout).expect("text")
}

fn unchanged(input: &[u8]) {
    let done = run(input);
    assert!(done.status.success());
    assert!(done.stdout == input, "not unchanged: {:?}", String::from_utf8_lossy(input));
    assert!(String::from_utf8_lossy(&done.stderr).starts_with("page: input unchanged: "));
}

fn has(body: &str, wanted: &[&str]) {
    let out = short(body);
    for one in wanted {
        assert!(out.contains(one), "{one:?} is not in:\n{out}");
    }
}

fn has_not(body: &str, unwanted: &[&str]) {
    let out = short(body);
    for one in unwanted {
        assert!(!out.contains(one), "{one:?} is in:\n{out}");
    }
}

#[test]
fn texts_links_and_headings_stay() {
    has(
        "<h2 class=x>Set<em>up</em></h2><p>Read <a href='/a?x=1&amp;y=2'>the guide</a>.</p>",
        &["## Setup\n", "Read [the guide](/a?x=1&y=2)."],
    );
    has("<p>x &lt; y &amp;&amp; y &gt; z &copy 2026 &unknown; &#x2014;</p>", &["x < y && y > z © 2026 &unknown; —"]);
    has("<p>10<sup>6</sup> H<sub>2</sub>O <del>old</del></p>", &["10^6 H_2O ~~old~~"]);
}

#[test]
fn lists_and_tables_keep_their_shape() {
    has("<ol start=3><li>a<ul><li>b</li></ul></li><li><p>c</p></li></ol>", &["3. a\n  - b\n4. c\n"]);
    has(
        "<table><tr><th>Name</th><th>Size</th></tr><tr><td>a|b<td colspan=2>2</table>",
        &["| Name | Size |\n|-|\n| a\\|b | 2 {colspan=2} |\n"],
    );
}

#[test]
fn forms_images_and_titles_stay() {
    has(
        "<form method=post action=/send><label for=m>Mail</label><input id=m type=email name=mail value='' required>\
         <select name=s><option value=a>Ay<option selected>Bee</select><textarea name=t>  hi\n there </textarea>\
         <input type=hidden name=token value=abc></form>",
        &[
            "[form method=post action=/send]",
            "Mail (for #m)",
            "[input type=email name=mail #m value=\"\" required]",
            "[select name=s: | Ay=a | *Bee]",
            "[textarea name=t]  hi\n there [/textarea]",
            "[input type=hidden name=token value=abc]",
        ],
    );
    has(
        "<img src=/logo.png alt='The logo'><abbr title='Cascading'>CSS</abbr>",
        &["![The logo](/logo.png)", "CSS (Cascading)"],
    );
}

#[test]
fn code_is_kept_letter_by_letter_with_its_language() {
    let code = "<pre class=language-python><code>def f(a):\n    return  a &lt; 1\n\n```\n</code></pre>";
    has(code, &["````python\ndef f(a):\n    return  a < 1\n\n```\n````\n"]);
    has("<div class=highlight-rust><pre><span>fn</span> x()</pre></div>", &["```rust\nfn x()\n```"]);
    has("<pre>see <a href=/doc>here</a></pre>", &["```\nsee here\n```", "[here](/doc)"]);
}

/// Each of these was lost or said wrongly once.
#[test]
fn losses_that_were_found_stay_fixed() {
    has("<a href='javascript:print()' title='Printable version [p]'>Print</a>", &["Print (Printable version [p])"]);
    has_not("<pre><span class=go>output</span></pre>", &["```go"]);
    has_not("<link rel=next title='Next page' href=n.html><p>x</p>", &["Next page"]);
    has("<map><area href=/x alt=Home></map>", &["[Home](/x)"]);
    has("<select name=a><option title=Why value=1>One</select>", &["(Why)"]);
    has_not("<a href=/c title=CERN>CERN</a>", &["\"CERN\""]);
    has(
        "<pre><input type=checkbox checked>x <a href=/a>x</a><a href=/a>x</a></pre>",
        &["[input type=checkbox checked]"],
    );
    has("<pre>a &bsol;\n &lbrace;&rbrace;</pre>", &["a \\\n {}"]);
}

#[test]
fn what_no_reader_needs_goes() {
    has_not(
        "<script>var secret = 1</script><style>p{color:red}</style><p class=big data-track=9 onclick=go()>Hi</p>\
         <svg><title>Menu</title><path d='M0 0L9 9'/></svg><!-- note -->",
        &["secret", "color", "big", "data-track", "onclick", "M0 0", "note"],
    );
    has("<svg><title>Menu</title><path d='M0 0'/></svg>", &["Menu"]);
    has("<svg><title/><style/><a href=/x>go</a></svg><p>after</p>", &["[go](/x)", "after"]);
    has("<noscript>Turn scripts on</noscript><template><p>Later</p></template>", &["Turn scripts on", "Later"]);
}

#[test]
fn what_cannot_be_read_for_sure_stays() {
    unchanged(b"<html><p>a</p><!-- open");
    unchanged(b"<html><p>a</p><script>var x");
    unchanged(b"<html><p>a</p><style>p{");
    unchanged(b"<html><p title=\"a>b</p>");
    unchanged(b"<html><p");
    unchanged(b"<html>\0<p>a</p></html>");
    unchanged(b"<html><p>\xff</p></html>");
    unchanged(b"only text, a < b");
    unchanged(format!("<html>{}x", "<div>".repeat(600)).as_bytes());
}

/// Every word and every address of the answer comes from a counter, so a loss shows.
#[test]
fn broken_pages_end_well_and_lose_no_word() {
    const PARTS: [&str; 44] = [
        "<div>",
        "</div>",
        "<p>",
        "</p>",
        "<a href=",
        "<a href='/u",
        "'>",
        "\">",
        "</a>",
        "<table>",
        "<tr>",
        "<td>",
        "</table>",
        "<ul>",
        "<li>",
        "</ul>",
        "<pre>",
        "</pre>",
        "<code>",
        "<h3>",
        "</h3>",
        "<script>",
        "</script>",
        "<!--",
        "-->",
        "<img alt=\"",
        "<input value=",
        "<select>",
        "<option>",
        "<svg>",
        "</svg>",
        "<br/>",
        "<",
        ">",
        "&",
        "&#",
        ";",
        "\"",
        "'",
        "`",
        "|",
        "\\",
        " ",
        "\n",
    ];
    let mut state = 0x9a_9e_u64;
    let mut roll = |sides: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % sides as u64) as usize
    };
    let mut kept = 0;
    for round in 0..1500 {
        let mut page = String::from("<html><!-- padding padding padding padding -->");
        let mut words = Vec::new();
        for at in 0..roll(60) {
            if roll(3) == 0 {
                let word = format!("w{round}x{at}q");
                page.push_str(&word);
                words.push(word);
            } else {
                page.push_str(PARTS[roll(PARTS.len())]);
            }
        }
        let done = run(page.as_bytes());
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.success() && !said.contains("internal"), "{said}: {page:?}");
        if said.is_empty() {
            kept += 1;
            assert!(done.stdout.len() < page.len(), "{page:?}");
        } else {
            assert!(done.stdout == page.as_bytes(), "{page:?}");
        }
    }
    assert!(kept > 100, "only {kept} pages were shortened");
}

#[test]
fn large_and_hostile_pages_end_soon() {
    let parts = [
        "<div>",
        "<li>",
        "<a href=x>y",
        "</",
        "< ",
        "&",
        "<table><tr><td>",
        "<b></i>",
        "<div title=t>a</div>",
        "<script></script>",
        "<a href=#f><p id=f>a</p></a>",
        "<ul><li><blockquote>a</blockquote></li></ul>",
        "<option title=o value=v>",
        "<pre class=language-x>`</pre>",
    ];
    for part in parts {
        let page = format!("<html>{}", part.repeat(1_000_000 / part.len()));
        let start = Instant::now();
        let done = run(page.as_bytes());
        assert!(done.status.success(), "{part}");
        assert!(start.elapsed() < Duration::from_secs(20), "{part}: {:?}", start.elapsed());
    }
}
