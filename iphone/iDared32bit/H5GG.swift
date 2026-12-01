/*
 * Load the H5GG game-cheating dylib at launch. H5GG runs in the host process
 * and scans its memory; the emulated guest's memory is part of that process,
 * so H5GG can search and edit guest values (e.g. coin counts).
 */
import Foundation
import Darwin

@_cdecl("idared_load_h5gg")
public func idaredLoadH5GG() {
    let path = Bundle.main.bundleURL.appendingPathComponent("H5GG.dylib").path
    if dlopen(path, RTLD_NOW | RTLD_GLOBAL) == nil {
        let reason = dlerror().map { String(cString: $0) } ?? "unknown error"
        print("iDared: failed to load H5GG: \(reason)")
    }
}