// The destination is the unique bus name of this daemon instance.
var destination = "@DESTINATION@";
var heartbeat = new QTimer();
var checking = false;
var pending = false;
var busy = false;
var active = true;

function stop() {
    if (!active) return;
    active = false;
    heartbeat.stop();
    workspace.cursorPosChanged.disconnect(position);
}

function position() {
    if (!active) return;
    if (busy) {
        pending = true;
        return;
    }
    busy = true;
    pending = false;
    var point = workspace.cursorPos;
    callDBus(destination, "@INPUT_PATH@", "org.pawser.Input", "Position",
             Math.round(point.x), Math.round(point.y), function (ok) {
        busy = false;
        if (!ok) stop();
        else if (pending) position();
    });
}

heartbeat.timeout.connect(function () {
    if (checking) return;
    checking = true;
    callDBus(destination, "@INPUT_PATH@", "org.pawser.Input", "Alive", function (ok) {
        checking = false;
        if (!ok) stop();
    });
});
workspace.cursorPosChanged.connect(position);
heartbeat.start(1000);
position();
