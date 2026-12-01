import ctypes
from _pyrepl.commands import end


class dijkstra:
    def __init__(self,
                 size: [int, int],
                 screen,
                 screen_size:int

                 ) -> None:
        self.size = size
        self.start = [-1, -1]
        self.end = [-1, -1]
        self.list_wall = {}
        self.screen = screen
        self.screen_size = screen_size
        self.count_wall = 1

lib = ctypes.CDLL("../lib-rust/target/release/lib_rust.dll")

lib.ping.argtypes = []
lib.ping.restype = ctypes.c_int32

def ping():
    print(lib.ping())



lib.convertion_tableau.argtypes = [
    ctypes.POINTER(ctypes.c_int32),
    ctypes.POINTER(ctypes.c_int32),
    ctypes.POINTER(ctypes.c_int32),
    ctypes.POINTER(ctypes.c_int32),
    ctypes.POINTER(ctypes.c_int32),
    ctypes.c_size_t
]

lib.convertion_tableau.restype = ctypes.c_void_p


lib.free_dijkstra.argtypes = [ctypes.c_void_p]
lib.free_dijkstra.restype = None

lib.run_dijkstra.argtypes = [
    ctypes.c_void_p,
    ctypes.POINTER(ctypes.c_size_t) ]
lib.run_dijkstra.restype = ctypes.POINTER(ctypes.c_int32)

lib.free_path.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
lib.free_path.restype = None

def convert_dijkstra(dij: dijkstra):
    if dij.start == [-1, -1] or dij.end == [-1, -1]:
        return


    wall = []
    cost = []
    for (x, y), cout in dij.list_wall.items():
        wall.append(x)
        wall.append(y)
        cost.append(cout)

    size_c = (ctypes.c_int32 * 2)(*dij.size)
    start_c = (ctypes.c_int32 * 2)(*dij.start)
    end_c = (ctypes.c_int32 * 2)(*dij.end)
    wall_c = (ctypes.c_int32 * len(wall))(*wall)
    cost_c = (ctypes.c_int32 * len(cost))(*cost)


    ptr = lib.convertion_tableau(size_c, start_c, end_c, wall_c, cost_c, len(cost))

    out_len = ctypes.c_size_t()
    res =lib.run_dijkstra(ptr, ctypes.byref(out_len))

    result = [(res[i], res[i+1]) for i in range(0, out_len.value, 2)]
    print(result)

    #print(ptr)
    #print(ptr is not None)

    lib.free_path(res, out_len.value)
    lib.free_dijkstra(ptr)

    return result