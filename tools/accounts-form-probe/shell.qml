//@ pragma UseQApplication
import Quickshell
import QtQuick
import "qml/core"
import "qml/designs/minimal"
import "qml/designs/minimal/blocks"
import "qml/designs/minimal/accounts"
import "qml/modules/accounts/accounts.js" as Accounts

// tools/accounts-form-probe: see run.sh.
ShellRoot {
    id: root

    function log(s) {
        console.log("PROBE " + s);
    }
    property int phase: 0

    // A fake accounts service: `add` answers what `reply` says.
    QtObject {
        id: fake
        property var signin: null
        property var check: null
        property var list: [
            {
                name: "work"
            }
        ]
        property string reply: "bad_url"
        property int adds: 0
        function errorText(kind) {
            return Accounts.errorText(kind);
        }
        function add(form, cb) {
            adds++;
            cb({
                ok: false,
                error: reply
            });
        }
        function test(form) {
        }
        function cancel() {
        }
    }

    FloatingWindow {
        implicitWidth: 668
        implicitHeight: 520
        visible: true
        color: Theme.surface

        Rectangle {
            id: page
            anchors.fill: parent
            color: Theme.surface

            AccountServiceAdd {
                id: form
                anchors.fill: parent
                anchors.margins: Look.space.xl
                service: fake
                step: 2
                testStep: 0
                lastStep: 2
                labels: ["Kind", "Server", "Done"]
                title: "Add an account"
                name: nameField.text.trim()
                formValues: ({
                        name: nameField.text.trim(),
                        url: urlField.text.trim()
                    })
                formKey: JSON.stringify([urlField.text, nameField.text])
                fieldProblems: ({
                        url: Accounts.urlProblem(urlField.text),
                        name: Accounts.nameProblem(nameField.text, fake.list.map(a => a.name))
                    })

                Row {
                    width: parent.width
                    spacing: Look.space.md

                    AccountFormField {
                        id: urlBox
                        width: (parent.width - Look.space.md) * 2 / 3
                        label: "Server address"
                        field: urlField
                        problem: form.problemOf("url")
                        showAll: form.showProblems
                        Field {
                            id: urlField
                            width: parent.width
                            fill: Theme.surfaceContainerHighest
                        }
                    }
                    AccountFormField {
                        id: nameBox
                        width: (parent.width - Look.space.md) / 3
                        label: "Name"
                        field: nameField
                        problem: form.problemOf("name")
                        showAll: form.showProblems
                        Field {
                            id: nameField
                            width: parent.width
                            fill: Theme.surfaceContainerHighest
                        }
                    }
                }
            }
        }
    }

    function state(): string {
        return "step=" + form.step + " url=\"" + (urlBox.problemShown ? urlBox.problem : "") + "\" urlMarked=" + urlField.error + " name=\"" + (nameBox.problemShown ? nameBox.problem : "") + "\" nameMarked=" + nameField.error + " formError=\"" + (form.errorField === "" ? form.error : "") + "\" adds=" + fake.adds;
    }

    Timer {
        interval: 300
        running: true
        repeat: true
        onTriggered: {
            switch (root.phase++) {
            case 1:
                log("fresh " + root.state());
                urlField.text = "https://music.example.org";
                urlField.forceActiveFocus();
                break;
            case 2:
                log("url typed, name untouched " + root.state());
                // Next with an empty name: stays, the name field says why.
                form.nextPressed();
                break;
            case 3:
                log("next with empty name " + root.state());
                if (Quickshell.env("PROBE_OUT"))
                    page.grabToImage(r => root.log("saved=" + r.saveToFile(Quickshell.env("PROBE_OUT"))));
                break;
            case 4:
                nameField.text = "my music";
                break;
            case 5:
                log("name with a space " + root.state());
                nameField.text = "work";
                break;
            case 6:
                log("name taken " + root.state());
                nameField.text = "books";
                break;
            case 7:
                log("name fine " + root.state());
                form.nextPressed();
                break;
            case 8:
                log("server said bad_url " + root.state());
                urlField.text = "https://music.example.org/";
                break;
            case 9:
                log("url edited " + root.state());
                fake.reply = "keyring";
                form.nextPressed();
                break;
            case 10:
                log("server said keyring " + root.state());
                Qt.quit();
                break;
            }
        }
    }
}
