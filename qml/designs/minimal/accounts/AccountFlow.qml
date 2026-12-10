import QtQuick

// Keys and focus for add / sign-in steps: the first field of a step takes
// focus; Enter moves to the next field, and in the last one (or on a step
// without fields) runs next() when ready; Esc runs back(). The steps' root
// passes its keys on: `Keys.onPressed: e => flow.handle(e)`.
//   form:   the item holding the fields (a field: a visible, enabled item
//           with an `input`, as Field and SecretField; in tree order)
//   stage:  anything that changes when other fields show (step, method…)
//   ready:  next() may run (the primary button's state)
//   next(), back(); focusFirst() (the first field, else the picked choice
//   or the first stop); stops(): the step's Tab stops; chose(advance): after a pick, next()
//   when `advance` and ready, else focus the step's first field
QtObject {
    id: root

    property Item form: null
    property string stage
    property bool ready: false

    signal next
    signal back

    function fields(): var {
        const out = [];
        const walk = item => {
            for (let k = 0; k < item.children.length; k++) {
                const c = item.children[k];
                if (!c.visible || !c.enabled)
                    continue;
                if (c.input !== undefined)
                    out.push(c);
                else
                    walk(c);
            }
        };
        if (form)
            walk(form);
        return out;
    }
    // The step's Tab stops (its own, in Tab order).
    function stops(): var {
        const out = [];
        if (!form)
            return out;
        const inside = item => {
            for (let p = item; p; p = p.parent)
                if (p === form)
                    return true;
            return false;
        };
        let cur = form.nextItemInFocusChain(true);
        while (cur && cur !== form && inside(cur) && !out.includes(cur) && out.length < 100) {
            out.push(cur);
            cur = cur.nextItemInFocusChain(true);
        }
        return out;
    }
    // The first field; on a step without one the picked choice (a
    // `selected` stop), else its first stop, else the form.
    function focusFirst(): void {
        const f = fields();
        if (f.length > 0) {
            f[0].forceActiveFocus();
            return;
        }
        const s = stops();
        const pick = s.find(x => x.selected === true) ?? s[0];
        if (pick)
            pick.forceActiveFocus();
        else
            form?.forceActiveFocus();
    }
    function chose(advance: bool): void {
        if (advance && ready)
            next();
        else
            later.restart();
    }
    function handle(e: var): void {
        if (e.key === Qt.Key_Escape) {
            e.accepted = true;
            back();
            return;
        }
        if (e.key !== Qt.Key_Return && e.key !== Qt.Key_Enter)
            return;
        e.accepted = true;
        const f = fields();
        const i = f.findIndex(x => x.activeFocus);
        if (i >= 0 && i < f.length - 1)
            f[i + 1].forceActiveFocus();
        else if (ready)
            next();
    }

    // After the step's fields are shown (a Timer: it dies with the steps).
    readonly property Timer later: Timer {
        interval: 0
        onTriggered: root.focusFirst()
    }
    onStageChanged: later.restart()
    Component.onCompleted: later.restart()
}
