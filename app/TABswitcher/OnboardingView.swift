import SwiftUI

struct OnboardingView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismissWindow) private var dismissWindow

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            VStack(alignment: .leading, spacing: 6) {
                Text("Tab Switcher нужны два разрешения").font(.title2.weight(.semibold))
                Text("Они нужны, чтобы заметить слово, набранное не в той раскладке, и перепечатать его. Нажатия клавиш не записываются и никуда не отправляются. Выученные слова хранятся только на этом Mac.")
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }

            step("Мониторинг ввода", "Позволяет видеть нажатия клавиш.",
                 granted: model.inputMonitoring, pane: "Privacy_ListenEvent")
            step("Универсальный доступ", "Позволяет стереть слово и напечатать исправленное.",
                 granted: model.accessibility, pane: "Privacy_Accessibility")

            if model.permitted, let error = model.startError {
                ErrorText(error)
                // macOS often lets a running process create the event tap only after a relaunch.
                Button("Перезапустить Tab Switcher", action: relaunch)
            } else {
                Text("Включите Tab Switcher в обоих списках. Окно закроется само, когда всё будет готово.")
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(28)
        .frame(width: 460)
        .task {
            // Runs only while the window is open: SwiftUI cancels it on close.
            // shortcut: retries start() every second (store + models reload) while a
            // non-permission error persists; watch input-source changes if that gets heavy.
            while !Task.isCancelled {
                model.refreshPermissions()
                if model.permitted {
                    model.start()
                    if model.running { return dismissWindow(id: "onboarding") }
                }
                try? await Task.sleep(for: .seconds(1))
            }
        }
    }

    private func relaunch() {
        let config = NSWorkspace.OpenConfiguration()
        config.createsNewApplicationInstance = true
        NSWorkspace.shared.openApplication(at: Bundle.main.bundleURL, configuration: config) { _, error in
            if error == nil { DispatchQueue.main.async { NSApp.terminate(nil) } }
        }
    }

    private func step(_ title: String, _ detail: String, granted: Bool, pane: String) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 12) {
            Image(systemName: granted ? "checkmark.circle.fill" : "circle")
                .foregroundStyle(granted ? AnyShapeStyle(.green) : AnyShapeStyle(.secondary))
                .font(.title3)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 4) {
                Text(title).font(.headline)
                Text(detail).foregroundStyle(.secondary)
                if granted {
                    Text("Разрешено").foregroundStyle(.secondary)
                } else {
                    Button("Открыть Системные настройки") {
                        model.requestPermissions()
                        let url = "x-apple.systempreferences:com.apple.preference.security?\(pane)"
                        NSWorkspace.shared.open(URL(string: url)!)
                    }
                    .padding(.top, 4)
                    Text("Переключатель уже включён, а статус не меняется? Удалите Tab Switcher из списка кнопкой «−» и включите снова: после обновления или пересборки macOS считает приложение новым.")
                        .font(.callout)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel("\(title): \(granted ? "разрешено" : "не разрешено")")
    }
}
