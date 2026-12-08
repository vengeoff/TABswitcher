import SwiftUI

struct ExceptionsView: View {
    @Environment(AppModel.self) private var model
    @State private var words: [String] = []
    @State private var query = ""
    @State private var newWord = ""
    @State private var selection = Set<String>()

    private var filtered: [String] {
        query.isEmpty ? words : words.filter { $0.localizedCaseInsensitiveContains(query) }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Слова, которые TABswitcher никогда не исправляет.").foregroundStyle(.secondary)
            HStack {
                TextField("Новое слово", text: $newWord).onSubmit(add)
                Button("Добавить", action: add).disabled(newWord.trimmingCharacters(in: .whitespaces).isEmpty)
            }
            TextField("Поиск", text: $query)
            List(filtered, id: \.self, selection: $selection) { Text($0) }
                .onDeleteCommand(perform: remove)
                .overlay {
                    if filtered.isEmpty {
                        Text(words.isEmpty ? "Исключений нет" : "Ничего не найдено").foregroundStyle(.secondary)
                    }
                }
            HStack {
                Button("Удалить", action: remove).disabled(selection.isEmpty)
                Spacer()
                Text("Всего: \(words.count)").foregroundStyle(.secondary)
            }
            if let error = model.error { ErrorText(error) }
        }
        .padding(20)
        .onAppear(perform: reload)
    }

    private func reload() {
        // Keeps model.error from the edit that triggered the reload.
        words = (try? model.core.exceptions()) ?? words
    }

    private func add() {
        let word = newWord.trimmingCharacters(in: .whitespaces)
        guard !word.isEmpty else { return }
        if model.attempt({ try model.core.addException(word: word) }) { newWord = "" }
        reload()
    }

    private func remove() {
        model.attempt { for w in selection { try model.core.removeException(word: w) } }
        selection = []
        reload()
    }
}
