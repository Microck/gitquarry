class Gitquarry < Formula
  desc "Terminal CLI for public GitHub repository search with explicit discovery controls"
  homepage "https://github.com/Microck/gitquarry"
  version "0.2.3"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.3/gitquarry-v0.2.3-aarch64-apple-darwin.tar.gz"
      sha256 "7214916710a2fb5c9ab420bb6c6ea15d6e5676ffb8be1986ae4e16d46e26214c"
    end

    if Hardware::CPU.intel?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.3/gitquarry-v0.2.3-x86_64-apple-darwin.tar.gz"
      sha256 "abdaec2b841165536baef7eecf541170d77c47e1aaa9cff52d7a058d75a73fc9"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.3/gitquarry-v0.2.3-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "5937b5c7cccef434b047f284c0748ffa5bc8b657ecea27351b3a89d4a8c50797"
    end

    if Hardware::CPU.intel?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.3/gitquarry-v0.2.3-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "d89b8abd38f0612c5d05307462c5dbb1f3c0e1965bf686a032a8b796c539c1f0"
    end
  end

  def install
    bin.install "gitquarry"
  end

  test do
    assert_match "Usage: gitquarry [OPTIONS] [COMMAND]", shell_output("#{bin}/gitquarry --help")
  end
end
