/** The link that opens an email to the address, its subject already written. */
export default function emailUrl(email: string, subject: string): string {
  return `mailto:${email}?subject=${encodeURIComponent(subject)}`;
}
