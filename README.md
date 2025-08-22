# fload

A command-line tool to easily load local fonts into your projects. Perfect for web development when you need to copy system fonts into your project's font directory.

## Features

- 🔍 **Smart Font Discovery**: Automatically searches system font directories on macOS, Windows, and Linux
- 📁 **Intelligent Directory Detection**: Finds existing font directories or creates new ones
- 🎯 **Pattern Matching**: Finds all font variants (bold, italic, etc.) for a given font family
- 🚀 **Cross-Platform**: Works on macOS, Windows, and Linux
- 📋 **Multiple Font Formats**: Supports TTF, OTF, WOFF, WOFF2, and EOT files

## Installation

### Quick Install (Recommended)

```bash
git clone https://github.com/yourusername/fload
cd fload
chmod +x install.sh
./install.sh
```

This will build and install `fload` to your local bin directory.

### From Source

```bash
git clone https://github.com/yourusername/fload
cd fload
cargo build --release
```

The binary will be available at `target/release/fload`. You can add it to your PATH or copy it to a directory in your PATH.

### Using Cargo

```bash
cargo install --path .
```

## Usage

### Basic Usage

Load a font family into your current directory:

```bash
fload Inter
```

This will:
1. Search for all fonts matching "Inter" in system directories
2. Look for existing font directories (fonts/, assets/fonts/, public/fonts/, etc.)
3. Create a `fonts/` directory if none exists
4. Copy all matching font files

### Options

```bash
fload [OPTIONS] <FONT_NAME>

Arguments:
  <FONT_NAME>  Font family name to search for (e.g., "Inter", "Roboto")

Options:
  -f, --fonts-dir <FONTS_DIR>  Custom fonts directory path (optional)
  -t, --target <TARGET>        Target directory to copy fonts to (defaults to current directory)
  -v, --verbose                Verbose output
  -h, --help                   Print help
  -V, --version                Print version
```

### Examples

**Load Inter fonts with verbose output:**
```bash
fload Inter --verbose
```

**Load fonts to a specific directory:**
```bash
fload "Roboto" --target ./my-project
```

**Use a custom font directory:**
```bash
fload "Custom Font" --fonts-dir ~/MyFonts
```

**Load fonts into an existing assets directory:**
```bash
# If your project has assets/fonts/, it will use that
fload "Source Code Pro"
```

## Font Directory Detection

fload will look for existing font directories in this order:
1. `fonts/`
2. `assets/fonts/`
3. `public/fonts/`
4. `static/fonts/`
5. `src/assets/fonts/`

If none are found, it creates a new `fonts/` directory.

## System Font Locations

The tool searches these directories by default:

### macOS
- `/Library/Fonts`
- `/System/Library/Fonts`
- `~/Library/Fonts`

### Windows
- `C:\Windows\Fonts`
- `%USERPROFILE%\AppData\Local\Microsoft\Windows\Fonts`

### Linux
- `/usr/share/fonts`
- `/usr/local/share/fonts`
- `~/.fonts`
- `~/.local/share/fonts`

## Web Development Usage Examples

### React/Next.js Projects

#### Standard React App
```bash
cd my-react-app
fload Inter
```

If you have a `public/fonts/` directory, fonts will be copied there automatically.

**CSS Usage:**
```css
@font-face {
  font-family: 'Inter';
  src: url('./fonts/Inter-Regular.ttf') format('truetype');
  font-weight: 400;
}

@font-face {
  font-family: 'Inter';
  src: url('./fonts/Inter-Bold.ttf') format('truetype');
  font-weight: 700;
}

body {
  font-family: 'Inter', sans-serif;
}
```

#### Next.js App Router
```bash
cd my-nextjs-app
fload "Source Code Pro"
```

**In your CSS/Tailwind:**
```css
@font-face {
  font-family: 'Source Code Pro';
  src: url('/fonts/SourceCodePro-Regular.ttf') format('truetype');
  font-weight: 400;
}

.code {
  font-family: 'Source Code Pro', monospace;
}
```

### Vue.js Projects

```bash
cd my-vue-app
fload Roboto --verbose
```

**In your main CSS file:**
```css
@font-face {
  font-family: 'Roboto';
  src: url('./assets/fonts/Roboto-Regular.ttf') format('truetype');
  font-weight: normal;
}

@font-face {
  font-family: 'Roboto';
  src: url('./assets/fonts/Roboto-Bold.ttf') format('truetype');
  font-weight: bold;
}
```

### Svelte/SvelteKit Projects

```bash
cd my-svelte-app
fload "JetBrains Mono"
```

**In your app.css:**
```css
@font-face {
  font-family: 'JetBrains Mono';
  src: url('/fonts/JetBrainsMono-Regular.ttf') format('truetype');
  font-weight: 400;
}

code {
  font-family: 'JetBrains Mono', monospace;
}
```

### Static Site Generators

#### Astro
```bash
cd my-astro-site
fload "Fira Code" --target ./public
```

#### Jekyll/Hugo
```bash
cd my-static-site
fload Merriweather --target ./static
```

### Express.js/Node.js Projects

```bash
cd my-express-app
fload "Open Sans" --target ./public
```

**In your HTML/template:**
```html
<link rel="stylesheet" href="/css/fonts.css">
```

**fonts.css:**
```css
@font-face {
  font-family: 'Open Sans';
  src: url('/fonts/OpenSans-Regular.ttf') format('truetype');
  font-weight: 400;
}
```

### Tailwind CSS Integration

After loading fonts with `fload`:

**tailwind.config.js:**
```javascript
module.exports = {
  theme: {
    extend: {
      fontFamily: {
        'inter': ['Inter', 'sans-serif'],
        'mono': ['Source Code Pro', 'monospace'],
      }
    }
  }
}
```

**Usage in HTML:**
```html
<h1 class="font-inter font-bold">Hello World</h1>
<code class="font-mono">console.log('Hello');</code>
```

## Common Font Combinations

### Modern Web Stack
```bash
fload Inter          # For UI text
fload "JetBrains Mono" # For code
fload "Playfair Display" # For headings
```

### Classic Professional
```bash
fload "Times New Roman"
fload Arial
fload "Courier New"
```

### Design-Forward
```bash
fload "SF Pro Display"  # macOS
fload Helvetica
fload "Source Sans Pro"
```

## Performance Tips

- Preload critical fonts in HTML head:
  ```html
  <link rel="preload" href="/fonts/Inter-Regular.ttf" as="font" type="font/ttf" crossorigin>
  ```
- Use font-display CSS property:
  ```css
  @font-face {
    font-family: 'Inter';
    src: url('./fonts/Inter-Regular.ttf') format('truetype');
    font-display: swap; /* Improves loading performance */
  }
  ```

## Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Troubleshooting

### Font Not Found
If a font isn't found, try:
- Checking the exact font name (case-insensitive matching is supported)
- Using `--verbose` to see which directories are being searched
- Specifying a custom fonts directory with `--fonts-dir`

### Font Name Matching
If `fload FontName` doesn't work, try:
- `fload "Font Name"` (with quotes for multi-word names)
- `fload FontName --verbose` (to see what's being searched)
- Check actual font file names in system directories

### Font Not Loading in Browser
1. Check file paths in CSS match actual file locations
2. Ensure font files are in publicly accessible directory
3. Add proper MIME types in server configuration if needed

### Permission Errors
On some systems, you might need appropriate permissions to read system font directories. Run with `--verbose` to see which directories are accessible.

### No Fonts Directory Created
Make sure you have write permissions in the target directory. The tool will create the fonts directory automatically if it doesn't exist.

<br />

&nbsp;<img src="./akshithio/light-logo.png#gh-dark-mode-only" alt="Akshith Garapati's Personal Icon - Doodle of Two Eyes Dark Mode" width ="24px" align = "left" /><img src="./akshithio/dark-logo.png#gh-light-mode-only" alt="Akshith Garapati's Personal Icon - Doodle of Two Eyes Dark Mode" width ="24px" align = "left" /> hello world! - aug 2025 