include <NopSCADlib/core.scad>
use <NopSCADlib/printed/foot.scad>
use <NopSCADlib/printed/printed_box.scad>

foot = Foot(d = 4, h = 3, t = 2, r = 1, screw = M2p5_pan_screw);
module foot_stl() foot(foot);

wall = 2;
top_thickness = 2;
base_wall = 1;
base_thickness = 5.5+base_wall;
inner_rad = 0;

width = 70;
depth = 50.2;
height = 21.5;

key_w = 51;
key_d = 33;

socket_w = 10;
socket_d = 25.3;
socket_h = 12;

usb_w=3;
usb_d=13;
usb_h=8;

pcb_h=1.65;

box2 = pbox(name = "smooth_box", wall = wall, top_t = top_thickness, base_t = base_thickness, radius = inner_rad, size = [width, depth, height], foot = foot);

module box2_case_stl() {
    difference() {
        pbox(box2);

        translate([(width-key_w)/2-6.7, -(depth - key_d)/2+5.7, 0])
        cube([key_w, key_d, 10], center=true);

        translate([-(width-socket_w)/2-wall, (depth - socket_d)/2-5.7, height-wall])
        cube([socket_w, socket_d, socket_h], center=true);

        translate([(width-usb_w)/2+wall, -(depth - usb_d)/2+18.2, usb_h/2+wall+7.4])
        cube([usb_w, usb_d, usb_h], center=true);
    }
}

module box2_base_stl()
    difference() {
        pbox_base(box2);

        translate([0, 0, base_thickness/2+base_wall/2]) {
            difference() {
                cube([width, depth, base_thickness-base_wall], center=true);
                pbox_screw_positions(box2) {
                    translate([0, 0, -pcb_h/2])
                    rotate([0, 0, -45])
                    cube([4, 4, base_thickness-pcb_h], center=true);
                }
            }
        }
    }

module box2_assembly()
assembly("box2") {
    stl_colour(pp1_colour) render() box2_case_stl();

    pbox_inserts(box2);

    translate_z(height + top_thickness + base_thickness + eps) vflip()
         %render() box2_base_stl();
}

box2_assembly();

//box2_base_stl();
