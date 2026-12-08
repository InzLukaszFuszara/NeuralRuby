# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

# Checks Markdown documentation for problems that make it harder to read with
# a screen reader or keyboard: heading structure, image alternative text,
# link text that makes sense out of context, and tables without headers.
#
# Usage: ruby .github/scripts/check_docs_accessibility.rb [FILE...]
# Without arguments it checks every tracked Markdown file.

# One Markdown file and the accessibility problems found in it.
class DocumentAccessibility
  # Link text that says nothing when a screen reader lists the links of a page.
  GENERIC_LINK_TEXT = [
    'here', 'click here', 'this', 'this link', 'link', 'more', 'read more', 'see more',
    'tutaj', 'tu', 'kliknij', 'kliknij tutaj', 'ten link', 'więcej', 'czytaj więcej', 'zobacz'
  ].freeze
  NAVIGATION_FILES = %w[_Sidebar.md _Footer.md].freeze
  FENCE = /\A\s*(```|~~~)/
  HEADING = /\A(\#{1,6})[ \t]+(.*?)[ \t#]*\z/
  IMAGE = /!\[([^\]]*)\]\(([^)\s]+)[^)]*\)/
  LINK = /(?<!!)\[([^\]]*)\]\(([^)\s]+)[^)]*\)/
  HTML_IMAGE = /<img\b[^>]*>/i
  TABLE_DELIMITER = /\A\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?\s*\z/

  attr_reader :problems

  def initialize(path)
    @path = path
    @problems = []
  end

  def check
    lines = prose_lines
    check_headings(lines)
    lines.each { |number, line| check_line(number, line) }
    check_tables(lines)
    self
  end

  private

  # Lines outside fenced code blocks, with inline code removed.
  def prose_lines
    in_fence = false
    File.readlines(@path, chomp: true, encoding: 'UTF-8').each_with_index.filter_map do |line, index|
      if line.match?(FENCE)
        in_fence = !in_fence
        next
      end
      [index + 1, line.gsub(/`[^`]*`/, '``')] unless in_fence
    end
  end

  def report(number, message)
    @problems << "#{@path}:#{number}: #{message}"
  end

  def check_headings(lines)
    headings = lines.filter_map do |number, line|
      match = line.match(HEADING)
      [number, match[1].length, match[2]] if match
    end
    check_title(headings) unless NAVIGATION_FILES.include?(File.basename(@path))
    check_heading_levels(headings)
  end

  def check_heading_levels(headings)
    headings.each_cons(2) do |(_, previous, _), (number, level, _)|
      report(number, "heading level jumps from h#{previous} to h#{level}") if level > previous + 1
    end
    headings.each { |number, _, text| report(number, 'empty heading') if text.strip.empty? }
  end

  def check_title(headings)
    titles = headings.select { |_, level, _| level == 1 }
    if titles.empty?
      report(1, 'document has no level-1 heading')
    elsif titles.size > 1
      titles.drop(1).each { |number, _, _| report(number, 'document has more than one level-1 heading') }
    end
    first = headings.first
    report(first[0], 'first heading is not level 1') if first && first[1] != 1
  end

  def check_line(number, line)
    line.scan(IMAGE) do |alt, _|
      report(number, 'image has no alternative text') if alt.strip.empty?
    end
    line.scan(HTML_IMAGE) do |tag|
      report(number, 'HTML image has no alt attribute') unless tag.match?(/\balt\s*=/i)
    end
    line.gsub(IMAGE, '').scan(LINK) { |text, target| check_link(number, text, target) }
  end

  def check_link(number, text, target)
    label = text.gsub(/[*_`]/, '').strip
    if label.empty?
      report(number, "link to #{target} has no text")
    elsif GENERIC_LINK_TEXT.include?(label.downcase)
      report(number, "link text “#{label}” does not describe #{target}")
    elsif label.match?(%r{\A[a-z][a-z0-9+.-]*://}i)
      report(number, "link text is a bare URL; describe #{target} instead")
    end
  end

  def check_tables(lines)
    lines.each_cons(2) do |(_, above), (number, line)|
      next unless line.match?(TABLE_DELIMITER)

      header = above.delete('|').strip
      report(number, 'table has an empty header row') if header.empty?
    end
  end
end

files = ARGV.empty? ? `git ls-files -- '*.md'`.split("\n") : ARGV
abort 'No Markdown files to check.' if files.empty?

problems = files.flat_map { |path| DocumentAccessibility.new(path).check.problems }
if problems.empty?
  puts "Accessibility check passed for #{files.size} Markdown files."
else
  warn problems
  abort "#{problems.size} accessibility problems in Markdown documentation."
end
