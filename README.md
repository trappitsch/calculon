# Calculon

Calculon is my try at an RPN calculator that I am missing on my computer. 
The keyboard layout is inspired by the 
[HP 32Sii](https://en.wikipedia.org/wiki/HP-32S) calculator, 
however, this version does aim to be feature complete. 
If you want to program something, well, you are at a computer, so you can do that easier somewhere else.

The calculator also has some additional features that I find useful and use frequently.

## Features

### Current

- RPN input with buttons or keyboard 
- Buttons that are fit for touch screens 
- An infinite stack (I guess limited by your memory or time), last 4 entries are always displayed 
- Basic and advanced arithmetic operations 
- Radian and degree mode 
- Yank values to clipboard by clicking on them (whatever is displayed is yanked)
- Display values in scientific notation (default), fixed point, HEX, or BIN. The first two options show 9 digits after the decimal point. 

### Planned

- A help popup for keyboard shortcuts to be displayed when `?` is pressed 
- A way to persist and load the stack and settings to disk 
- Factorial function
- Allow HEX, BIN input (currently, all input is interpreted as decimal)
- An icon for the application
- Binaries for Windows, MacOS, and Linux as releases

### Not planned 

- Conversions (i.e., F to C, cm to inch)
- STO, RCL functions 
- Programming capabilities
- Statistics functions 


## Thanks 

The GUI is built using [slint](https://slint.dev/) 
and the color scheme is inspired by [Catpuccin](https://catppuccin.com/).

## Issues, comments, etc.

If you find this calculator useful, have suggestions, find bugs, 
please let me know by opening an issue or sending me a message!

