mov ax, 1
add ax, 100
mul ax, 100
div ax, 2

push "  1 + 2 + ... + 100 = "
int 10
push ax
int 10
int 11
