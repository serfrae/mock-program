gen-codama:
	rm -rf codama
	git clone --single-branch --branch main https://github.com/Solana-ZH/codama-py.git && \
	cd codama-py && \
	pnpm install && \
	pnpm build && \
	pnpm run genpy -i ../target/idl/mock_program.json -d ../codama
	rm -rf codama-py \