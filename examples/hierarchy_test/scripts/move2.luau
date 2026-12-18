local runvy = require("runvy")

function start(ctx: runvy.ScriptContext)
	ctx:GetComponent(runvy.Transform)
end

function update(ctx: runvy.ScriptContext)
	local t = ctx:GetComponent(runvy.Transform)
	if t then
		local dir = runvy.vec2(0.0, 0.0)
		if ctx.input:is_key_pressed("ArrowRight") then dir.x = dir.x + 1 end
		if ctx.input:is_key_pressed("ArrowLeft") then dir.x = dir.x - 1 end
		if ctx.input:is_key_pressed("ArrowUp") then dir.y = dir.y + 1 end
		if ctx.input:is_key_pressed("ArrowDown") then dir.y = dir.y - 1 end

		if runvy.length2(dir) > 0 then
            dir = runvy.normalize2(dir)
        end

        local speed = 100.0
        t.position.x = t.position.x + dir.x * speed * ctx.dt
        t.position.y = t.position.y + dir.y * speed * ctx.dt
	end
end
