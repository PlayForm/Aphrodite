/** @type {import('prettier').Config} */
export default {
	// =========================================================================
	// Core formatting
	// =========================================================================
	arrowParens: "always",
	bracketSameLine: true,
	bracketSpacing: true,
	cursorOffset: -1,
	embeddedLanguageFormatting: "auto",
	endOfLine: "lf",
	htmlWhitespaceSensitivity: "css",
	insertPragma: false,
	jsxSingleQuote: false,
	printWidth: 80,
	proseWrap: "always",
	quoteProps: "preserve",
	requirePragma: false,
	semi: true,
	singleQuote: false,
	tabWidth: 4,
	trailingComma: "all",
	useTabs: true,
	vueIndentScriptAndStyle: true,

	// =========================================================================
	// Plugins - the shared base set, filtered to what this repo has a surface
	// for (Rust + Markdown + Python + shell + a little JSON/YAML/TOML):
	//   installed  @ianvs/prettier-plugin-sort-imports, packagejson, sh, toml
	//   rejected   prettier-plugin-astro          - no .astro files
	//              prettier-plugin-tailwindcss    - no tailwind.config.js
	//              prettier-plugin-organize-attributes - no HTML/JSX surface
	// A declared plugin that is absent from node_modules aborts every run, so
	// the list stays short on purpose.
	// =========================================================================
	plugins: [
		"@ianvs/prettier-plugin-sort-imports",

		"prettier-plugin-packagejson",

		// Shell script support
		"prettier-plugin-sh",

		// TOML support (inert while .prettierignore excludes *.toml)
		"prettier-plugin-toml",
	],

	// =========================================================================
	// Plugin: sort imports
	// =========================================================================
	importOrder: [
		"^@core/(.*)$",

		"",

		"^@server/(.*)$",

		"",

		"^@ui/(.*)$",

		"",

		"^[./]",
	],

	importOrderParserPlugins: ["typescript", "jsx", "decorators-legacy"],

	importOrderTypeScriptVersion: "5.5.4",

	// =========================================================================
	// File overrides
	// =========================================================================
	overrides: [
		// YAML - 2 spaces, no tabs
		{
			files: "*.{yml,yaml}",

			options: {
				useTabs: false,
				tabWidth: 2,
			},
		},

		// JSON - 2 spaces (.editorconfig convention)
		{
			files: "*.json",

			options: {
				useTabs: false,
				tabWidth: 2,
			},
		},

		// package.json - strict JSON, no trailing commas
		{
			files: "package.json",

			options: {
				useTabs: false,
				tabWidth: 2,
				trailingComma: "none",
			},
		},

		// JavaScript / JSX
		{
			files: "*.{js,mjs,cjs,jsx}",

			options: {
				parser: "babel",
			},
		},

		// TypeScript / TSX
		{
			files: "*.{ts,mts,cts,tsx}",

			options: {
				parser: "typescript",
			},
		},

		// Markdown - tabs/4, but always reflow prose to printWidth 80.
		// Without proseWrap "always" (the old config used "preserve") Prettier
		// only normalises tables/lists and leaves long prose lines untouched,
		// which is what made .hermes markdown look unformatted.
		{
			files: "*.md",

			options: {
				useTabs: true,
				tabWidth: 4,
				proseWrap: "always",
			},
		},
	],
};
