import QtQuick
import "../../../core"
import "../../../modules/accounts"
import "../../../modules/accounts/accounts.js" as Accounts

// An add or sign-in-again form run by an app's accounts service
// (`service`: signin, check, test, add, login, cancel, errorText): the
// server step tests first (Enter tests, then goes on once it passed; or
// "Continue without testing"), the last step submits, the sign-in the
// service runs for this name ends it (done: finished(name); an error:
// shown). The app adds its fields and its steps' words.
//   service:    the app's accounts singleton
//   name:       the account's name; formValues: what is sent
//   formKey:    the values a test covers (a change needs a new test)
//   testStep:   the server step; testable: its address is given
//   lastStep:   the step that submits; stepReady: the other steps' ready
//   errorExtra: errorText's second argument (undefined: none)
//   opensBrowser: a browser step of the sign-in this form started opens its
//              page once (the press on the primary button was the ask);
//              never otherwise, never a second time by itself
//   fillPage:  the server this form signs in to, told to the vault so its
//              autofill offers that server's logins at the fields (default
//              formValues.url, else the account's)
//   fieldProblems: {field: words} of this step's fields ("" : fine;
//              accounts.js nameProblem, urlProblem); Next with one stays and
//              shows them all (showProblems), each under its field
//   problemOf(field): the field's problem, or the service's error when it
//              belongs to that field (bad_name, taken: "name"; bad_url: "url")
//   finished(name)
AccountAddFrame {
    id: add

    property var service: null
    property string name: ""
    property var formValues: ({})
    property string formKey: ""
    property int testStep: 2
    property bool testable: false
    property int lastStep: 2
    property bool stepReady: true
    property var errorExtra: undefined
    property string testedKey: ""
    property bool skipTest: false
    // Enter on an untested server step tests, then goes on if it passed.
    property bool testThenNext: false
    property bool opensBrowser: false
    property string openedUrl: ""
    property var fieldProblems: ({})
    property bool showProblems: false
    // The service's last error kind (its field: errorField).
    property string errorKind: ""
    readonly property bool stepValid: Object.values(fieldProblems).every(p => !p)
    property string fillPage: (formValues?.url ?? "") || (again?.url ?? "")
    readonly property VaultFill vaultPage: VaultFill {
        page: add.fillPage
    }
    readonly property var signin: service?.signin?.account === name ? service.signin : null
    readonly property var check: service?.check?.account === name ? service.check : null
    readonly property bool passed: check?.step === "done" && check.ok === true && testedKey === formKey
    readonly property bool untested: step === testStep && !again && !passed && !skipTest

    signal finished(string name)

    ready: !busy && (untested ? testable && check?.step !== "checking" : stepReady)
    primaryEnabled: ready && !untested
    backText: step > 1 && !again && !busy ? "Back" : "Cancel"
    busyShown: busy && signin?.step !== "browser"
    browserUrl: signin?.url ?? ""

    errorField: Accounts.errorField(errorKind)

    onNextPressed: next()
    property bool _built: false
    Component.onCompleted: _built = true
    onStepChanged: if (_built)
        showProblems = false
    // An edit answers a field's error from the service.
    onFormKeyChanged: if (errorField !== "") {
        error = "";
        errorKind = "";
    }
    onBackPressed: back()
    onPassedChanged: if (passed && testThenNext) {
        testThenNext = false;
        next();
    }
    onSigninChanged: {
        if (!busy || !signin)
            return;
        if (signin.step === "browser" && opensBrowser && (signin.url ?? "") !== "" && signin.url !== openedUrl) {
            openedUrl = signin.url;
            AppScope.openUrl(signin.url);
        }
        if (signin.step === "done") {
            busy = false;
            add.finished(name);
        } else if (signin.step === "error") {
            busy = false;
            fail(signin.error ?? "");
        }
    }

    function errorOf(kind: string): string {
        return errorExtra === undefined ? service.errorText(kind) : service.errorText(kind, errorExtra);
    }
    function problemOf(field: string): string {
        return fieldProblems[field] || (errorField === field ? error : "");
    }
    function fail(kind: string): void {
        errorKind = kind;
        error = errorOf(kind);
        if (errorField !== "")
            showProblems = true;
    }
    function runTest(goOn: bool): void {
        testThenNext = goOn;
        testedKey = formKey;
        service.test(formValues);
    }
    function next(): void {
        if (!stepValid) {
            showProblems = true;
        } else if (untested) {
            runTest(true);
        } else if (step < lastStep) {
            error = "";
            errorKind = "";
            step++;
        } else {
            submit();
        }
    }
    function back(): void {
        if (step > 1 && !again && !busy)
            step--;
        else
            cancel();
    }
    function submit(): void {
        error = "";
        errorKind = "";
        openedUrl = "";
        busy = true;
        const cb = r => {
            if (!r.ok) {
                add.busy = false;
                add.fail(r.error ?? "");
            }
        };
        if (again)
            service.login(again.name, formValues, cb);
        else
            service.add(formValues, cb);
    }
    function cancel(): void {
        if (busy)
            service.cancel();
        busy = false;
        add.cancelled();
    }
}
