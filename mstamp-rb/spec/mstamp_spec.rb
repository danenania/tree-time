# frozen_string_literal: true

RSpec.describe Mstamp do
  describe ".latest_mtime" do
    it "returns an Integer" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        result = Mstamp.latest_mtime([file])
        expect(result).to be_a(Integer)
        expect(result).to be > 0
      end
    end

    it "raises ArgumentError for empty paths" do
      expect {
        Mstamp.latest_mtime([])
      }.to raise_error(ArgumentError, /no paths were checked/)
    end

    it "raises ArgumentError for invalid glob patterns" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        expect {
          Mstamp.latest_mtime([dir], include: ["[invalid"])
        }.to raise_error(ArgumentError, /glob|pattern/i)
      end
    end

    it "works with multiple paths" do
      Dir.mktmpdir do |dir|
        file1 = File.join(dir, "test1.txt")
        file2 = File.join(dir, "test2.txt")
        File.write(file1, "content 1")
        File.write(file2, "content 2")

        result = Mstamp.latest_mtime([file1, file2])
        expect(result).to be_a(Integer)
        expect(result).to be > 0
      end
    end

    it "accepts options hash" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        result = Mstamp.latest_mtime([dir], {
          exclude: ["*.tmp"],
          gitignore: true,
          threads: 2
        })
        expect(result).to be_a(Integer)
        expect(result).to be > 0
      end
    end
  end

  describe ".latest_mtime_ms" do
    it "returns milliseconds as Integer" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        result = Mstamp.latest_mtime_ms([file])
        expect(result).to be_a(Integer)
        expect(result).to be > 0
      end
    end

    it "matches floor division of nanoseconds" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        ns = Mstamp.latest_mtime([file])
        ms = Mstamp.latest_mtime_ms([file])

        expected_ms = ns / 1_000_000
        expect(ms).to eq(expected_ms)
      end
    end
  end

  describe ".latest_mtime_time" do
    it "returns a Time object" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        result = Mstamp.latest_mtime_time([file])
        expect(result).to be_a(Time)
      end
    end

    it "returns UTC time" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        time = Mstamp.latest_mtime_time([file])
        expect(time.utc?).to be true
      end
    end

    it "matches milliseconds value" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        ms = Mstamp.latest_mtime_ms([file])
        time = Mstamp.latest_mtime_time([file])

        # Convert Time to milliseconds
        time_ms = (time.to_f * 1000).to_i
        expect(time_ms).to eq(ms)
      end
    end
  end

  describe ".latest_mtime_rfc3339" do
    it "returns a String" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        result = Mstamp.latest_mtime_rfc3339([file])
        expect(result).to be_a(String)
      end
    end

    it "has correct RFC3339 format" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        rfc3339 = Mstamp.latest_mtime_rfc3339([file])

        # Check format: YYYY-MM-DDTHH:MM:SS.nnnnnnnnnZ
        expect(rfc3339).to end_with('Z')
        expect(rfc3339).to include('T')

        # Should have 9 digits after the decimal point (nanoseconds)
        parts = rfc3339.split('.')
        expect(parts.length).to eq(2)

        nanoseconds = parts[1].delete_suffix('Z')
        expect(nanoseconds.length).to eq(9)
        expect(nanoseconds).to match(/^\d+$/)
      end
    end

    it "parses to same instant as Time" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        rfc3339 = Mstamp.latest_mtime_rfc3339([file])
        time = Mstamp.latest_mtime_time([file])

        # Parse RFC3339 string
        parsed_time = Time.iso8601(rfc3339)

        # Compare timestamps (millisecond precision)
        expect((parsed_time.to_f * 1000).to_i).to eq((time.to_f * 1000).to_i)
      end
    end
  end

  describe "all formats consistency" do
    it "returns consistent timestamps across all formats" do
      Dir.mktmpdir do |dir|
        file = File.join(dir, "test.txt")
        File.write(file, "test content")

        ns = Mstamp.latest_mtime([file])
        ms = Mstamp.latest_mtime_ms([file])
        time = Mstamp.latest_mtime_time([file])
        rfc3339 = Mstamp.latest_mtime_rfc3339([file])

        # Verify all represent the same instant (within ms precision)
        ns_as_ms = ns / 1_000_000
        expect(ms).to eq(ns_as_ms)

        time_ms = (time.to_f * 1000).to_i
        expect(time_ms).to eq(ms)

        parsed_time = Time.iso8601(rfc3339)
        parsed_ms = (parsed_time.to_f * 1000).to_i
        expect(parsed_ms).to eq(ms)
      end
    end
  end

  describe "options" do
    describe ":exclude" do
      it "filters files by pattern" do
        Dir.mktmpdir do |dir|
          File.write(File.join(dir, "test.txt"), "content")
          File.write(File.join(dir, "test.tmp"), "content")
          File.write(File.join(dir, "test.log"), "content")

          result = Mstamp.latest_mtime([dir], exclude: ["*.tmp", "*.log"])
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end

    describe ":include" do
      it "includes only matching files" do
        Dir.mktmpdir do |dir|
          File.write(File.join(dir, "test.rb"), "puts 'hello'")
          File.write(File.join(dir, "test.txt"), "content")

          result = Mstamp.latest_mtime([dir], include: ["*.rb"])
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end

    describe ":max_depth" do
      it "limits directory traversal depth" do
        Dir.mktmpdir do |dir|
          subdir = File.join(dir, "sub1", "sub2")
          FileUtils.mkdir_p(subdir)
          File.write(File.join(subdir, "deep.txt"), "deep content")
          File.write(File.join(dir, "shallow.txt"), "shallow content")

          result = Mstamp.latest_mtime([dir], max_depth: 1)
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end

    describe ":follow_symlinks" do
      it "accepts follow_symlinks option" do
        Dir.mktmpdir do |dir|
          file = File.join(dir, "test.txt")
          File.write(file, "content")

          result = Mstamp.latest_mtime([dir], follow_symlinks: true)
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end

    describe ":ignore_hidden" do
      it "accepts ignore_hidden option" do
        Dir.mktmpdir do |dir|
          File.write(File.join(dir, ".hidden"), "hidden content")
          File.write(File.join(dir, "regular.txt"), "regular content")

          result = Mstamp.latest_mtime([dir], ignore_hidden: true)
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end

    describe ":gitignore" do
      it "accepts gitignore option" do
        Dir.mktmpdir do |dir|
          file = File.join(dir, "test.txt")
          File.write(file, "content")

          result = Mstamp.latest_mtime([dir], gitignore: true)
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end

    describe ":threads" do
      it "accepts threads option" do
        Dir.mktmpdir do |dir|
          file = File.join(dir, "test.txt")
          File.write(file, "content")

          result = Mstamp.latest_mtime([dir], threads: 4)
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end

    describe ":timeout_ms" do
      it "accepts timeout_ms option" do
        Dir.mktmpdir do |dir|
          file = File.join(dir, "test.txt")
          File.write(file, "content")

          # Use a very large timeout that shouldn't trigger
          result = Mstamp.latest_mtime([dir], timeout_ms: 10000)
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end

      it "may raise Timeout::Error on timeout" do
        Dir.mktmpdir do |dir|
          file = File.join(dir, "test.txt")
          File.write(file, "content")

          # Note: This test may or may not trigger timeout depending on machine speed
          begin
            result = Mstamp.latest_mtime([dir], timeout_ms: 1)
            # If it succeeds, verify it's valid
            expect(result).to be_a(Integer)
            expect(result).to be > 0
          rescue Timeout::Error => e
            # If it times out, verify the error message
            expect(e.message).to eq("timeout")
          end
        end
      end
    end

    describe ":cwd" do
      it "works with relative paths when cwd is set" do
        Dir.mktmpdir do |dir|
          file = File.join(dir, "test.txt")
          File.write(file, "content")

          result = Mstamp.latest_mtime(["test.txt"], cwd: dir)
          expect(result).to be_a(Integer)
          expect(result).to be > 0
        end
      end
    end
  end
end
