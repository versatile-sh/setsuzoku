class Setsuzoku < Formula
  desc "Calls the AI tool that a benchmark has proven, and otherwise changes nothing"
  homepage "https://github.com/versatile-sh/setsuzoku"
  version "{version}"
  license "MIT"

  on_intel do
    url "https://github.com/versatile-sh/setsuzoku/releases/download/v{version}/setsuzoku-linux-x86_64.tar.gz"
    sha256 "{x86_64}"
  end
  on_arm do
    url "https://github.com/versatile-sh/setsuzoku/releases/download/v{version}/setsuzoku-linux-aarch64.tar.gz"
    sha256 "{aarch64}"
  end

  depends_on :linux

  def install
    bin.install "setsuzoku"
    pkgshare.install "units", "table.tsv", "start.tsv", "LIBRARIES.txt"
  end

  def caveats
    <<~TEXT
      One command shows what we recommend, asks, and sets it up:
        setsuzoku start
      To take it away, with the hooks of Claude Code if you ran `setsuzoku setup`:
        setsuzoku removal --yes; brew uninstall setsuzoku
    TEXT
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/setsuzoku --version")
  end
end
