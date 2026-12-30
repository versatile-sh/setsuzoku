/** A line of the program's own words, where what stands between backticks is code. */
export function Coded({ text }: { text: string }) {
  return text.split('`').map((part, index) => (index % 2 ? <code key={index}>{part}</code> : part));
}
