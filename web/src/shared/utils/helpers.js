/** Cheap deep-equality for the plain settings objects that arrive in messages. */
export const isSame = (a, b) => JSON.stringify(a) === JSON.stringify(b)
