# 标签中间的 _ 只是为了视觉上更显眼，为了阅读，不是必须。多单词组合应该用 _ 分割。

	mov ds, 0
	mov ax, "Please input 10 numbers: "
	push ax
	int 10
	int 11

	mov cx, -10
loop1:
	mov ax, "No "
	mov bx, cx
	add bx, 11
	add ax, bx
	add ax, ": "
	push ax
	int 10
	int 2
	dec bx
	pop [bx]

	inc cx
	jnc loop1

	mov [10], [0]
	mov [11], [0]
	mov cx, 9

loop2:
	mov ax, cx
__compare_greater__:
	cmp [ax], [10]
	cmp flag, 1
	mov cx, flag
	add cx, 1
	jnc __handle_greater__
__compare_smaller__:
	cmp [ax], [11]
	cmp -1, flag
	mov cx, flag
	add cx, 1
	jnc __handle_smaller__
__compared__:
	mov cx, ax
	dec cx
	jnc loop2
	jmp end

__handle_greater__:
	mov [10], [ax]
	jmp __compare_smaller__
__handle_smaller__:
	mov [11], [ax]
	jmp __compared__

end:
	push "numbers: "
	int 10

	mov cx, -10
loop3:
	mov ax, cx
	add ax, 10
	push [ax]
	int 10
	push ", "
	int 10
	inc cx
	jnc loop3
	int 11

	push "max: "
	int 10
	push [10]
	int 10
	int 11
	push "min: "
	int 10
	push [11]
	int 10
	int 11
