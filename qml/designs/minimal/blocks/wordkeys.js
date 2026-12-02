.pragma library

// Ctrl+Backspace / Ctrl+Delete for every text input: delete to the previous /
// next word boundary (a word is a run of non-space characters). In a password
// field the boundaries are not visible, so Ctrl+Backspace clears it all.
// handle(input, event) returns true when it took the key (event.accepted set).

const Key_Backspace = 0x01000003;
const Key_Delete = 0x01000007;
const ControlModifier = 0x04000000;
const ShiftModifier = 0x02000000;
const AltModifier = 0x08000000;
const MetaModifier = 0x10000000;

function wordStart(text, pos) {
    let i = pos;
    while (i > 0 && /\s/.test(text[i - 1]))
        i--;
    while (i > 0 && !/\s/.test(text[i - 1]))
        i--;
    return i;
}

function wordEnd(text, pos) {
    let i = pos;
    while (i < text.length && /\s/.test(text[i]))
        i++;
    while (i < text.length && !/\s/.test(text[i]))
        i++;
    return i;
}

function handle(input, event) {
    const key = event.key;
    if (key !== Key_Backspace && key !== Key_Delete)
        return false;
    const mods = event.modifiers;
    if ((mods & ControlModifier) === 0 || (mods & (ShiftModifier | AltModifier | MetaModifier)) !== 0)
        return false;
    if (input.readOnly)
        return false;
    const password = input.echoMode === 2 /* TextInput.Password */ || input.echoMode === 1; /* NoEcho */
    const text = input.text;
    if (input.selectionStart !== input.selectionEnd)
        input.remove(input.selectionStart, input.selectionEnd);
    else if (key === Key_Backspace)
        input.remove(password ? 0 : wordStart(text, input.cursorPosition), password ? text.length : input.cursorPosition);
    else if (!password)
        input.remove(input.cursorPosition, wordEnd(text, input.cursorPosition));
    event.accepted = true;
    return true;
}
