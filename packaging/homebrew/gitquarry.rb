class Gitquarry < Formula
  desc "Terminal CLI for public GitHub repository search with explicit discovery controls"
  homepage "https://github.com/Microck/gitquarry"
  version "0.2.2"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.2/gitquarry-v0.2.2-aarch64-apple-darwin.tar.gz"
      sha256 "742be87af94fa846870c183eef0fbe2e9d56d29341aa74857c63bab8e757dfa2"
    end

    if Hardware::CPU.intel?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.2/gitquarry-v0.2.2-x86_64-apple-darwin.tar.gz"
      sha256 "54a0770c58663f72183db564ff32fc20d9f4104ab57370600be46a546cd68879"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.2/gitquarry-v0.2.2-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "f4f53d4593e59b28bd4cb1f08d6cbd9a3630c8ebb81873c0a512a4436a325457"
    end

    if Hardware::CPU.intel?
      url "https://github.com/Microck/gitquarry/releases/download/v0.2.2/gitquarry-v0.2.2-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "b493335b6b7ea89abb6efd02f370766b0478e0c9927c49160e6ce0ed39c02734"
    end
  end

  def install
    bin.install "gitquarry"
  end

  test do
    assert_match "Usage: gitquarry [OPTIONS] [COMMAND]", shell_output("#{bin}/gitquarry --help")
  end
end
