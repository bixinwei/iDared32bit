/*
 * Floating cheat window: three switches (infinite health / headshot kill /
 * infinite ammo) for a specific guest game, defaulting to OFF. Toggling writes
 * or restores the patched bytes in the guest's memory (via the Rust bridge).
 */
import UIKit

@_silgen_name("idared_set_cheat_toggles")
private func idaredSetCheatToggles(_ bits: UInt32)

@_cdecl("idared_show_cheat_menu")
public func idaredShowCheatMenu() {
    DispatchQueue.main.async {
        CheatMenu.shared.present()
    }
}

private final class CheatMenu {
    static let shared = CheatMenu()
    private var window: UIWindow?
    private let hpSwitch = UISwitch()
    private let headshotSwitch = UISwitch()
    private let ammoSwitch = UISwitch()

    private init() {}

    private func currentBits() -> UInt32 {
        var bits: UInt32 = 0
        if hpSwitch.isOn { bits |= 1 }
        if headshotSwitch.isOn { bits |= 2 }
        if ammoSwitch.isOn { bits |= 4 }
        return bits
    }

    @objc private func changed() {
        idaredSetCheatToggles(currentBits())
    }

    func present() {
        guard window == nil else { return }
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        guard let scene = scenes.first(where: { $0.activationState == .foregroundActive }) else {
            return
        }

        // Float just above SDL's render window.
        var level = UIWindow.Level(rawValue: UIWindow.Level.alert.rawValue + 1)
        if let sdlClass = NSClassFromString("SDL_uikitviewcontroller"),
           let source = scene.windows.first(where: {
               $0.rootViewController?.isKind(of: sdlClass) == true
           }) {
            level = UIWindow.Level(rawValue: source.windowLevel.rawValue + 1)
        }

        let w = UIWindow(windowScene: scene)
        w.windowLevel = level
        w.backgroundColor = .clear
        w.isOpaque = false
        w.isHidden = false
        w.rootViewController = makeContent()
        window = w
    }

    private func makeContent() -> UIViewController {
        let vc = UIViewController()
        vc.view.backgroundColor = .clear

        let panel = UIView()
        panel.backgroundColor = UIColor(white: 0.06, alpha: 0.92)
        panel.layer.cornerRadius = 14
        panel.layer.borderWidth = 1
        panel.layer.borderColor = UIColor.systemCyan.withAlphaComponent(0.4).cgColor
        vc.view.addSubview(panel)
        panel.frame = CGRect(x: 12, y: 60, width: 190, height: 150)

        func addRow(_ title: String, _ sw: UISwitch, y: CGFloat) {
            let label = UILabel()
            label.text = title
            label.textColor = .white
            label.font = .systemFont(ofSize: 13, weight: .semibold)
            panel.addSubview(label)
            panel.addSubview(sw)
            label.frame = CGRect(x: 12, y: y + 5, width: 110, height: 25)
            sw.frame = CGRect(x: 128, y: y, width: 51, height: 31)
            sw.onTintColor = .systemGreen
            sw.addTarget(self, action: #selector(changed), for: .valueChanged)
        }

        addRow("无限血量", hpSwitch, y: 14)
        addRow("爆头必杀", headshotSwitch, y: 56)
        addRow("无限子弹", ammoSwitch, y: 98)

        return vc
    }
}