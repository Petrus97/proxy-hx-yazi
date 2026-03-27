# Helix + Yazi Proxy Plugin
This is a simple Zellij Plugin that allows Helix and Yazi to "communicate" through pipes.<br>
This plugin has been made to avoid too slow shell script to make the interaction. You can think it about like a mitm.

> This had been tested only on Zellij 0.44

## Install
Prerequisites
```
  rust
  make
  zellij
  helix
  yazi
```
Building
```
  git clone https://github.com/Petrus97/proxy-hx-yazi
  cd proxy-hx-yazi
  cargo build
```
To test the installation
```
  make test
```
To add to your configs, check the test configs


## How it works
The plugin is preloaded in Zellij configuration.

> TODO: Need to firgure out how to avoid asking permissions

```kdl
load_plugins {
  "file:/path/to/proxy-hx-yazi.wasm"
}
```
Two command types through zellij pipes have been defined, for now not really extensible but can think about it in the future.
1. `reveal:` is used in the _Helix_ keybind, it will take the full path of the file and reveal in in _Yazi_. The following keybind is sent to the pane through *stdin*
```
  g+Space -> Open the change directory dialog -> write the path -> Enter
```
2. `open:` is used as a opened in _Yazi_, this will pipe all the selected files to the current _Helix_ pane.
```
  ESC -> write `:open <file1> <file2>` from selection -> Enter
```

## View logs for further development
*Zellij*
```
tail -f  $TMPDIR/zellij-501/zellij-log/zellij.log
```
To log inside the plugin, use the `eprintln` as STDERR is redirected to the log file.
*Yazi*
```
tail -f ~/.local/state/yazi/yazi.log
```
To view the logs in yazi, it must be run with the env variable `YAZI_LOG=debug yazi`

# Credits
- [yazelix](https://github.com/luccahuguet/yazelix) from which I took inspiration. Go here if you want a more full IDE experience, for personal need I just needed this fast interaction without the use of scripts.
