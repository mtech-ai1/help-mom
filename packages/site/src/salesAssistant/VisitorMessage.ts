/**
 * What the visitor says: text they typed, or a quick reply they picked, whose
 * text is its label and whose id tells exactly what it stands for.
 */
interface VisitorMessage {
  text: string;
  quickReplyId?: string;
}

export default VisitorMessage;
