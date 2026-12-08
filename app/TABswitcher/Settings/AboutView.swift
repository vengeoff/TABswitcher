import SwiftUI

struct AboutView: View {
    let updaterEnabled: Bool

    private var privacy: String {
        let network = updaterEnabled ? "В сеть обращается только для проверки обновлений (Sparkle)." : "В сеть не обращается."
        return "Бесплатная программа с открытым исходным кодом. \(network) Нажатия клавиш не записываются и никуда не отправляются. Выученные слова хранятся только на этом Mac."
    }
    private var version: String {
        let info = Bundle.main.infoDictionary
        return "\(info?["CFBundleShortVersionString"] as? String ?? "?") (\(info?["CFBundleVersion"] as? String ?? "?"))"
    }

    var body: some View {
        Form {
            Section {
                LabeledContent("Версия", value: version)
                LabeledContent("Лицензия", value: "MIT")
                Text(privacy)
                    .foregroundStyle(.secondary)
            }
            Section("Данные") {
                Text("Частотные словари построены на списках FrequencyWords (Hermit Dave) из данных OpenSubtitles и распространяются по лицензии CC BY-SA 4.0.")
                    .foregroundStyle(.secondary)
                Link("FrequencyWords", destination: URL(string: "https://github.com/hermitdave/FrequencyWords")!)
                Link("Лицензия CC BY-SA 4.0", destination: URL(string: "https://creativecommons.org/licenses/by-sa/4.0/")!)
            }
        }
        .formStyle(.grouped)
    }
}
