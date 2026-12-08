import AppKit
import SwiftUI

struct HotkeysView: View {
    @Environment(AppModel.self) private var model
    /// The action being recorded; one recorder at a time.
    @State private var recording: WritableKeyPath<FfiSettings, String>?
    @State private var monitor: Any?
    @State private var hint: String?

    private var actions: [(title: String, key: WritableKeyPath<FfiSettings, String>)] {
        [
            ("Исправить последнее слово", \.hotkeyConvertLast),
            ("Исправить выделенный текст", \.hotkeyConvertSelection),
            ("Транслитерировать выделенный текст", \.hotkeyTransliterate),
            ("Сменить регистр выделенного текста", \.hotkeyToggleCase),
            ("Пауза", \.hotkeyPause),
        ]
    }

    var body: some View {
        Form {
            Section {
                ForEach(actions, id: \.title) { action in
                    LabeledContent(action.title) { field(action.key) }
                }
            } footer: {
                Text("Нажмите на поле, затем нужное сочетание с ⌘, ⌃ или ⌥. Esc отменяет запись.")
                    .foregroundStyle(.secondary)
            }
            if let hint { Section { ErrorText(hint) } }
            if let error = model.settingsError { Section { ErrorText(error) } }
        }
        .formStyle(.grouped)
        .onDisappear(perform: stop)
    }

    private func field(_ key: WritableKeyPath<FfiSettings, String>) -> some View {
        HStack(spacing: 4) {
            Button {
                recording == key ? stop() : record(key)
            } label: {
                Text(recording == key ? "Нажмите сочетание…" : Hotkey.display(model.settings[keyPath: key]))
                    .frame(minWidth: 130)
            }
            Menu {
                Button("Двойной Shift") { assign("double:shift", to: key) }
                Button("Отключить") { assign("", to: key) }
            } label: {
                Image(systemName: "ellipsis.circle")
            }
            .menuStyle(.borderlessButton)
            .menuIndicator(.hidden)
            .fixedSize()
            .accessibilityLabel("Другие варианты")
        }
    }

    private func record(_ key: WritableKeyPath<FfiSettings, String>) {
        stop()
        recording = key
        monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { event in
            MainActor.assumeIsolated {
                if event.keyCode == 53 {
                    stop()
                } else if let s = Hotkey.encode(flags: event.modifierFlags, keyCode: event.keyCode) {
                    stop()
                    assign(s, to: key)
                } else {
                    hint = "Нужна клавиша ⌘, ⌃ или ⌥; ⇧ можно добавить к ним."
                }
            }
            return nil
        }
    }

    private func stop() {
        if let monitor { NSEvent.removeMonitor(monitor) }
        monitor = nil
        recording = nil
        hint = nil
    }

    private func assign(_ value: String, to key: WritableKeyPath<FfiSettings, String>) {
        if !value.isEmpty,
           let other = actions.first(where: { $0.key != key && model.settings[keyPath: $0.key] == value }) {
            hint = "\(Hotkey.display(value)) уже назначено действию «\(other.title)»."
            return
        }
        hint = nil
        model.update { $0[keyPath: key] = value }
    }
}

enum Hotkey {
    /// Mods in the order the core expects, with their display symbols.
    private static let mods: [(String, NSEvent.ModifierFlags, String)] = [
        ("cmd", .command, "⌘"), ("ctrl", .control, "⌃"), ("opt", .option, "⌥"), ("shift", .shift, "⇧"),
    ]
    /// Display order used by macOS menus.
    private static let displayOrder = ["ctrl", "opt", "shift", "cmd"]

    static func encode(flags: NSEvent.ModifierFlags, keyCode: UInt16) -> String? {
        let names = mods.filter { flags.contains($0.1) }.map(\.0)
        // A plain or Shift-only key would fire while typing.
        guard names.contains(where: { $0 != "shift" }), keyCode < 128 else { return nil }
        return (names + [String(keyCode)]).joined(separator: "+")
    }

    static func display(_ s: String) -> String {
        if s.isEmpty { return "Не задано" }
        if s == "double:shift" { return "Двойной Shift" }
        var parts = s.split(separator: "+").map(String.init)
        guard let code = parts.popLast().flatMap(UInt16.init) else { return s }
        let symbols = displayOrder.filter(parts.contains).compactMap { n in mods.first { $0.0 == n }?.2 }
        return symbols.joined() + key(code)
    }

    /// US ANSI key names by virtual keycode (keycodes are layout-independent).
    private static func key(_ code: UInt16) -> String {
        let ansi = Array("ASDFHGZXCV§BQWERYT123465=97-80]OU[IP↩LJ'K;\\,/NM.⇥")
        if Int(code) < ansi.count { return String(ansi[Int(code)]) }
        let named: [UInt16: String] = [
            49: "Пробел", 50: "`", 51: "⌫", 53: "⎋", 117: "⌦", 115: "↖", 119: "↘", 116: "⇞", 121: "⇟",
            123: "←", 124: "→", 125: "↓", 126: "↑",
            122: "F1", 120: "F2", 99: "F3", 118: "F4", 96: "F5", 97: "F6",
            98: "F7", 100: "F8", 101: "F9", 109: "F10", 103: "F11", 111: "F12",
        ]
        return named[code] ?? "#\(code)"
    }

    #if DEBUG
    static func selfCheck() {
        assert(display("ctrl+opt+17") == "⌃⌥T")
        assert(display("opt+shift+49") == "⌥⇧Пробел")
        assert(display("ctrl+opt+35") == "⌃⌥P")
        assert(display("cmd+shift+48") == "⇧⌘⇥")
        assert(display("double:shift") == "Двойной Shift")
        assert(encode(flags: [.shift, .option, .control, .command], keyCode: 8) == "cmd+ctrl+opt+shift+8")
        assert(encode(flags: [], keyCode: 8) == nil)
        assert(encode(flags: .shift, keyCode: 8) == nil)
        assert(encode(flags: [.shift, .option], keyCode: 49) == "opt+shift+49")
        assert(encode(flags: .command, keyCode: 200) == nil)
    }
    #endif
}
