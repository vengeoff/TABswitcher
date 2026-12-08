import SwiftUI

struct MenuBarView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.openSettings) private var openSettings
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("TABswitcher").font(.headline)
                Spacer()
                if model.running {
                    if let lang = model.layout {
                        LangBadge(lang: lang)
                    }
                    Toggle("Исправлять раскладку", isOn: model.binding(\.enabled))
                        .toggleStyle(.switch)
                        .labelsHidden()
                }
            }

            status

            Divider()

            VStack(alignment: .leading, spacing: 6) {
                Text("Последние исправления").font(.subheadline).foregroundStyle(.secondary)
                if model.recent.isEmpty {
                    Text("Пока ничего не исправлено").foregroundStyle(.secondary)
                }
                ForEach(model.recent) { s in
                    HStack(spacing: 6) {
                        Text(s.from).foregroundStyle(.secondary)
                        Image(systemName: "arrow.right").foregroundStyle(.secondary).imageScale(.small)
                        Text(s.to)
                        Spacer()
                        Text(s.lang.badge).font(.caption).foregroundStyle(.secondary)
                    }
                    .lineLimit(1)
                    .accessibilityElement(children: .combine)
                }
            }

            Divider()

            HStack {
                Button("Настройки…") {
                    NSApp.activate()
                    openSettings()
                }
                .keyboardShortcut(",")
                Spacer()
                Button("Завершить") { NSApp.terminate(nil) }
                    .keyboardShortcut("q")
            }
        }
        .padding(14)
        .frame(width: 300)
    }

    @ViewBuilder private var status: some View {
        if !model.running {
            VStack(alignment: .leading, spacing: 8) {
                ErrorText(model.error ?? "Нужны разрешения «Мониторинг ввода» и «Универсальный доступ».")
                Button("Выдать разрешения…") {
                    openWindow(id: "onboarding")
                    NSApp.activate()
                }
            }
        } else if !model.settings.enabled {
            Text("На паузе. Включить снова: \(Hotkey.display(model.settings.hotkeyPause)).")
                .foregroundStyle(.secondary)
        } else {
            Text("Исправляет слова, набранные не в той раскладке.").foregroundStyle(.secondary)
        }
    }
}

struct LangBadge: View {
    let lang: FfiLang

    var body: some View {
        Text(lang.badge)
            .font(.caption.weight(.semibold))
            .padding(.horizontal, 6)
            .padding(.vertical, 2)
            .background(.quaternary, in: RoundedRectangle(cornerRadius: 4))
            .accessibilityLabel(lang == .en ? "Раскладка: английская" : "Раскладка: русская")
    }
}

/// An inline error: the icon carries the color, the text stays at full contrast.
struct ErrorText: View {
    let text: String

    init(_ text: String) { self.text = text }

    var body: some View {
        Label {
            Text(text).fixedSize(horizontal: false, vertical: true)
        } icon: {
            Image(systemName: "exclamationmark.triangle.fill").symbolRenderingMode(.multicolor)
        }
    }
}
