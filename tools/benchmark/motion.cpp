// Only for the private virtual KWin instance launched by the benchmark.
#include <KWayland/Client/fakeinput.h>
#include <KWayland/Client/registry.h>
#include <QCoreApplication>
#include <QPointF>
#include <chrono>
#include <thread>
#include <iostream>
#include <wayland-client.h>

int main(int argc, char **argv) {
    QCoreApplication app(argc, argv);
    if (qgetenv("WAYLAND_DISPLAY") != "paw-test" ||
        qgetenv("HOME") != qgetenv("XDG_RUNTIME_DIR")) return 1;
    auto display = wl_display_connect("paw-test");
    if (!display) return 2;
    using namespace KWayland::Client;
    Registry registry;
    FakeInput *input = nullptr;
    QObject::connect(&registry, &Registry::fakeInputAnnounced,
        [&](quint32 name, quint32 version) { input = registry.createFakeInput(name, version); });
    registry.create(display);
    registry.setup();
    wl_display_roundtrip(display);
    if (!input) return 3;
    input->authenticate("PawserTest", "Isolated virtual KWin benchmark");
    wl_display_roundtrip(display);
    const bool trace = qgetenv("MODE") == "trace";
    auto start = std::chrono::steady_clock::now();
    for (int i = 0; i < 3600; ++i) {
        std::this_thread::sleep_until(start + std::chrono::nanoseconds(i * 1000000000LL / 60));
        if (trace) {
            auto now = std::chrono::system_clock::now().time_since_epoch();
            std::cout << std::chrono::duration_cast<std::chrono::microseconds>(now).count() << '\n';
        }
        input->requestPointerMoveAbsolute(QPointF(100 + std::abs(i % 120 - 60) * 10, 300));
        if (wl_display_flush(display) < 0) return 4;
    }
    wl_display_roundtrip(display);
}
