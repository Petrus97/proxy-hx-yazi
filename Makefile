test:
	cargo build
	zellij --config-dir=./zellij_test_config --layout ./work.kdl

clean:
	rm -rf ./target
